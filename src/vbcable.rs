//! Guided download and launch of the official VB-Cable driver installer.

use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;

use serde_json::{json, Value};

use crate::util::{http_agent, lock, open_url, shell_execute};

const PAGE: &str = "https://vb-audio.com/Cable/";
const FALLBACKS: [&str; 2] = [
    "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip",
    "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack45.zip",
];
const MAX_SIZE: u64 = 50_000_000;

struct Status {
    /// idle | downloading | extracting | waiting | uac_cancelled | fallback_browser | installed | error
    stage: &'static str,
    progress: u8,
    error: Option<String>,
}

static STATUS: Mutex<Status> = Mutex::new(Status { stage: "idle", progress: 0, error: None });

fn set(stage: &'static str, progress: u8, error: Option<String>) {
    *lock(&STATUS) = Status { stage, progress, error };
}

pub fn status() -> Value {
    let s = lock(&STATUS);
    json!({ "stage": s.stage, "progress": s.progress, "error": s.error })
}

pub fn mark_installed() {
    set("installed", 100, None);
}

pub fn install() -> Value {
    {
        let mut s = lock(&STATUS);
        if !matches!(s.stage, "downloading" | "extracting") {
            *s = Status { stage: "downloading", progress: 5, error: None };
            thread::spawn(|| {
                if let Err(e) = run() {
                    set("error", 0, Some(e.to_string()));
                }
            });
        }
    }
    status()
}

fn run() -> Result<(), Box<dyn Error>> {
    let dir = std::env::temp_dir().join("SoundX_VBCable");
    let extracted = dir.join("extracted");
    let _ = fs::remove_dir_all(&extracted);
    fs::create_dir_all(&extracted)?;
    let archive = dir.join("VBCABLE.zip");

    let agent = http_agent();
    let mut last_error = String::from("Download failed");
    let downloaded = download_urls(&agent).iter().any(|url| match download(&agent, url, &archive) {
        Ok(()) => true,
        Err(e) => {
            last_error = e.to_string();
            false
        }
    });
    if !downloaded {
        open_url(PAGE);
        set("fallback_browser", 0, Some(last_error));
        return Ok(());
    }

    set("extracting", 90, None);
    extract(&archive, &extracted)?;
    let Some(setup) = find_setup(&extracted) else {
        open_url(PAGE);
        set("fallback_browser", 0, Some("Setup executable not found inside archive".into()));
        return Ok(());
    };
    if shell_execute("runas", &setup.to_string_lossy(), None, setup.parent()) {
        set("waiting", 100, None);
    } else {
        set("uac_cancelled", 0, Some("Administrator elevation was cancelled".into()));
    }
    Ok(())
}

fn download_urls(agent: &ureq::Agent) -> Vec<String> {
    let page = agent
        .get(PAGE)
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .unwrap_or_default();
    let mut urls = parse_urls(&page);
    for fallback in FALLBACKS {
        if !urls.iter().any(|u| u == fallback) {
            urls.push(fallback.into());
        }
    }
    urls
}

/// Driver pack links on the page. The file is run elevated, so only the vendor's hosts count.
fn parse_urls(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for part in html.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>')) {
        let Some(rest) = part.strip_prefix("https://") else {
            continue;
        };
        let host = rest.split('/').next().unwrap_or("");
        let trusted = host == "vb-audio.com" || host.ends_with(".vb-audio.com");
        let file = rest.rsplit('/').next().unwrap_or("").to_lowercase();
        let is_pack = file.starts_with("vbcable_driver_pack") && file.ends_with(".zip");
        if trusted && is_pack && !urls.iter().any(|u| u == part) {
            urls.push(part.into());
        }
    }
    urls
}

fn download(agent: &ureq::Agent, url: &str, target: &Path) -> Result<(), Box<dyn Error>> {
    let mut response = agent.get(url).call()?;
    let total = response.body().content_length().unwrap_or(0);
    let mut reader = response.body_mut().with_config().limit(MAX_SIZE).reader();
    let mut file = File::create(target)?;
    let mut buffer = [0u8; 65_536];
    let mut received = 0u64;
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])?;
        received += n as u64;
        if let Some(percent) = (received * 80).checked_div(total) {
            set("downloading", 5 + percent.min(80) as u8, None);
        }
    }
    if received <= 50_000 {
        return Err("Downloaded file is incomplete".into());
    }
    Ok(())
}

fn extract(archive: &Path, target: &Path) -> Result<(), Box<dyn Error>> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let path = target.join(entry.enclosed_name().ok_or("Unsafe archive path detected")?);
        if entry.is_dir() {
            fs::create_dir_all(&path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        std::io::copy(&mut entry, &mut File::create(&path)?)?;
    }
    Ok(())
}

fn find_setup(dir: &Path) -> Option<PathBuf> {
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, &mut files);
    ["VBCABLE_Setup_x64.exe", "VBCABLE_Setup.exe"].iter().find_map(|name| {
        files
            .iter()
            .find(|f| f.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)))
            .cloned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vendor_links_are_accepted() {
        let html = r#"<a href="https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack50.zip">x</a>
            <a href='https://evil.example/VBCABLE_Driver_Pack50.zip'>y</a>
            <a href="https://evilvb-audio.com/VBCABLE_Driver_Pack50.zip">z</a>"#;
        assert_eq!(parse_urls(html), ["https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack50.zip"]);
    }
}
