//! Captures individual applications through WASAPI process loopback.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use wasapi::{DeviceEnumerator, Direction};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

use crate::decode::Frame;
use crate::engine::{update_meter, AtomicF32, Ring};
use crate::stream::{Source, Stream};
use crate::util::{lock, num_or, truthy};

struct AppSource {
    pid: u32,
    name: String,
    raw_name: String,
    volume: AtomicF32,
    muted: AtomicBool,
    level: AtomicF32,
    ring: Arc<Ring>,
    stream: Mutex<Option<Stream>>,
}

impl AppSource {
    fn start(&self) {
        let mut stream = lock(&self.stream);
        if stream.is_some() {
            return;
        }
        let ring = self.ring.clone();
        match Stream::capture(Source::Process(self.pid), move |frames| ring.push(frames)) {
            Ok(s) => *stream = Some(s),
            Err(e) => eprintln!("Error capturing {} ({}): {e}", self.name, self.pid),
        }
    }

    fn stop(&self) {
        *lock(&self.stream) = None;
        self.ring.clear();
        self.level.set(0.0);
    }

    fn state(&self) -> Value {
        json!({
            "pid": self.pid,
            "name": self.name,
            "raw_name": self.raw_name,
            // Rounded so that 0.8 does not turn into 0.800000011920929 in the UI and config.
            "volume": (self.volume.get() as f64 * 1000.0).round() / 1000.0,
            "muted": self.muted.load(Ordering::Relaxed),
            "level": self.level.get(),
            "is_running": lock(&self.stream).is_some()
        })
    }
}

#[derive(Default)]
pub struct AppMixer {
    sources: Mutex<Vec<Arc<AppSource>>>,
}

impl AppMixer {
    fn snapshot(&self) -> Vec<Arc<AppSource>> {
        lock(&self.sources).clone()
    }

    fn get(&self, pid: u32) -> Option<Arc<AppSource>> {
        lock(&self.sources).iter().find(|s| s.pid == pid).cloned()
    }

    pub fn is_empty(&self) -> bool {
        lock(&self.sources).is_empty()
    }

    pub fn add(&self, pid: u32, name: &str, raw_name: &str, volume: f64, muted: bool, start: bool) {
        let source = {
            let mut sources = lock(&self.sources);
            if sources.iter().any(|s| s.pid == pid) {
                return;
            }
            let source = Arc::new(AppSource {
                pid,
                name: name.into(),
                raw_name: if raw_name.is_empty() { name } else { raw_name }.into(),
                volume: AtomicF32::new(volume.max(0.0) as f32),
                muted: AtomicBool::new(muted),
                level: AtomicF32::default(),
                ring: Arc::new(Ring::new(960, 4800)),
                stream: Mutex::new(None),
            });
            sources.push(source.clone());
            source
        };
        if start {
            source.start();
        }
    }

    /// Re-adds saved applications that are currently running.
    pub fn restore(&self, saved: &[Value], start: bool) {
        let available = self.available();
        let same = |a: &Value, b: &Value| {
            let (a, b) = (a.as_str().unwrap_or(""), b.as_str().unwrap_or(""));
            !a.is_empty() && a.to_lowercase() == b.to_lowercase()
        };
        for item in saved {
            let found = available
                .iter()
                .find(|a| same(&item["raw_name"], &a["raw_name"]) || same(&item["name"], &a["name"]));
            if let Some(app) = found {
                self.add(
                    app["pid"].as_u64().unwrap_or(0) as u32,
                    app["name"].as_str().unwrap_or(""),
                    app["raw_name"].as_str().unwrap_or(""),
                    num_or(&item["volume"], 1.0),
                    truthy(&item["muted"]),
                    start,
                );
            }
        }
    }

    pub fn remove(&self, pid: u32) {
        let removed = {
            let mut sources = lock(&self.sources);
            let index = sources.iter().position(|s| s.pid == pid);
            index.map(|i| sources.remove(i))
        };
        if let Some(source) = removed {
            source.stop();
        }
    }

    pub fn set_volume(&self, pid: u32, volume: f64) {
        if let Some(s) = self.get(pid) {
            s.volume.set(volume.max(0.0) as f32);
        }
    }

    pub fn set_muted(&self, pid: u32, muted: bool) {
        if let Some(s) = self.get(pid) {
            s.muted.store(muted, Ordering::Relaxed);
        }
    }

    pub fn start_all(&self) {
        self.snapshot().iter().for_each(|s| s.start());
    }

    pub fn stop_all(&self) {
        self.snapshot().iter().for_each(|s| s.stop());
    }

    pub fn states(&self) -> Vec<Value> {
        self.snapshot().iter().map(|s| s.state()).collect()
    }

    pub fn levels(&self) -> Value {
        self.snapshot().iter().map(|s| (s.pid.to_string(), json!(s.level.get()))).collect()
    }

    /// Adds all sources to `out`; called from the audio thread.
    pub fn mix(&self, out: &mut [Frame], scratch: &mut [Frame]) {
        for source in lock(&self.sources).iter() {
            // Always drain, so that unmuting continues with current audio.
            let count = source.ring.pull(scratch);
            let gain = if source.muted.load(Ordering::Relaxed) { 0.0 } else { source.volume.get() };
            for (o, s) in out.iter_mut().zip(&scratch[..count]) {
                o[0] += s[0] * gain;
                o[1] += s[1] * gain;
            }
            update_meter(&source.level, &scratch[..count], gain, out.len());
        }
    }

    /// Capturable processes: current sources first, then those with an audio session.
    pub fn available(&self) -> Vec<Value> {
        let processes = processes();
        let own = own_process_tree(&processes);
        let audio = audio_session_pids();
        let active: HashSet<u32> = self.snapshot().iter().map(|s| s.pid).collect();

        let mut apps: Vec<(bool, bool, String, Value)> = processes
            .iter()
            .filter(|(pid, p)| **pid > 4 && !p.name.is_empty() && !own.contains(pid))
            .filter(|(_, p)| !IGNORED.contains(&p.name.to_lowercase().as_str()))
            .map(|(pid, p)| {
                let name = display_name(&p.name);
                let (is_active, has_audio) = (active.contains(pid), audio.contains(pid));
                let value = json!({
                    "pid": pid, "raw_name": p.name, "name": name, "title": name,
                    "has_audio": has_audio, "active": is_active
                });
                (!is_active, !has_audio, name.to_lowercase(), value)
            })
            .collect();
        apps.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
        apps.into_iter().map(|a| a.3).collect()
    }
}

const IGNORED: &[&str] = &[
    "soundxrouter.exe", "audiodg.exe", "svchost.exe", "explorer.exe", "system", "conhost.exe", "registry",
    "aggregatorhost.exe", "shellexperiencehost.exe", "searchhost.exe", "startmenuexperiencehost.exe",
    "textinputhost.exe", "applicationframehost.exe", "securityhealthservice.exe", "taskhostw.exe",
    "runtimebroker.exe", "sihost.exe", "dllhost.exe", "smartscreen.exe", "services.exe", "lsass.exe",
    "wininit.exe", "winlogon.exe",
];

struct Process {
    parent: u32,
    name: String,
}

fn processes() -> HashMap<u32, Process> {
    let mut map = HashMap::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return map;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            map.insert(
                entry.th32ProcessID,
                Process {
                    parent: entry.th32ParentProcessID,
                    name: String::from_utf16_lossy(&entry.szExeFile[..len]),
                },
            );
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    map
}

/// This process and its WebView2 helpers, which must never be captured (feedback).
fn own_process_tree(processes: &HashMap<u32, Process>) -> HashSet<u32> {
    let mut own = HashSet::from([std::process::id()]);
    loop {
        let before = own.len();
        own.extend(
            processes
                .iter()
                .filter(|(_, p)| own.contains(&p.parent))
                .map(|(pid, _)| *pid)
                .collect::<Vec<_>>(),
        );
        if own.len() == before {
            return own;
        }
    }
}

/// Processes with an audio session on any playback device.
fn audio_session_pids() -> HashSet<u32> {
    let mut pids = HashSet::new();
    let Ok(collection) = DeviceEnumerator::new().and_then(|e| e.get_device_collection(Direction::Render)) else {
        return pids;
    };
    for device in collection.into_iter().flatten() {
        let Ok(sessions) = device.get_iaudiosessionmanager().and_then(|m| m.get_audiosessionenumerator()) else {
            continue;
        };
        for i in 0..sessions.get_count().unwrap_or(0) {
            if let Ok(pid) = sessions.get_session(i).and_then(|s| s.get_process_id()) {
                pids.insert(pid);
            }
        }
    }
    pids
}

fn display_name(raw: &str) -> String {
    let raw = raw.trim();
    let name = match raw.len().checked_sub(4).and_then(|i| raw.get(i..).map(|ext| (i, ext))) {
        Some((i, ext)) if ext.eq_ignore_ascii_case(".exe") => &raw[..i],
        _ => raw,
    };
    let key = name.to_lowercase().replace(['-', '_', ' '], "");
    let known = match key.as_str() {
        "discord" => "Discord",
        "steam" => "Steam",
        "spotify" => "Spotify",
        "chrome" => "Google Chrome",
        "brave" => "Brave Browser",
        "msedge" => "Microsoft Edge",
        "firefox" => "Mozilla Firefox",
        "opera" => "Opera",
        "operagx" => "Opera GX",
        "telegram" => "Telegram",
        "teams" => "Microsoft Teams",
        "skype" => "Skype",
        "vlc" => "VLC Media Player",
        "obs64" | "obs32" => "OBS Studio",
        "steelseriessonar" => "SteelSeries Sonar",
        "steelseriesengine" => "SteelSeries Engine",
        "steelseriesgg" => "SteelSeries GG",
        "voicemod" => "Voicemod",
        "voicechangernativeclient" => "Voice Changer (RVC Client)",
        "voicechanger" => "Voice Changer (RVC)",
        "wokada" => "W-Okada Voice Changer",
        "devenv" => "Visual Studio",
        "code" => "Visual Studio Code",
        "valorant" => "VALORANT",
        "cs2" => "Counter-Strike 2",
        "csgo" => "Counter-Strike",
        "gta5" => "Grand Theft Auto V",
        "leagueclient" => "League of Legends",
        "epicgameslauncher" => "Epic Games Launcher",
        _ => return title_case(name),
    };
    known.into()
}

/// "myCoolApp_x" -> "My Cool App X"
fn title_case(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut spaced = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '-' || c == '_' {
            spaced.push(' ');
            continue;
        }
        if i > 0 && c.is_ascii_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if next_lower || prev.is_ascii_lowercase() || prev.is_ascii_digit() {
                spaced.push(' ');
            }
        }
        spaced.push(c);
    }
    let words: Vec<String> = spaced
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            let first = c.next().map(|f| f.to_uppercase().to_string()).unwrap_or_default();
            first + &c.as_str().to_lowercase()
        })
        .collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_readable() {
        assert_eq!(display_name("chrome.exe"), "Google Chrome");
        assert_eq!(display_name("voice-changer-native-client.exe"), "Voice Changer (RVC Client)");
        assert_eq!(display_name("myCoolApp_x.EXE"), "My Cool App X");
        assert_eq!(display_name("ığü"), "Iğü");
    }

    #[test]
    fn mute_silences_but_keeps_draining() {
        let mixer = AppMixer::default();
        mixer.add(999_999, "Test", "", 0.5, false, false);
        let source = mixer.get(999_999).unwrap();
        let (mut out, mut scratch) = ([[0.0; 2]; 480], [[0.0; 2]; 480]);
        source.ring.push(&[[0.8; 2]; 1920]);
        mixer.mix(&mut out, &mut scratch);
        assert!((out[0][0] - 0.4).abs() < 1e-6);
        mixer.set_muted(999_999, true);
        out = [[0.0; 2]; 480];
        mixer.mix(&mut out, &mut scratch);
        assert_eq!(out[0], [0.0; 2]);
    }
}
