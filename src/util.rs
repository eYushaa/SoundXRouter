//! Paths, JSON coercion and small Win32 helpers.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use serde_json::Value;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::UI::Shell::{SetCurrentProcessExplicitAppUserModelID, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONERROR, MB_OK, SHOW_WINDOW_CMD, SW_SHOWNORMAL,
};

/// Directory of the executable: config, presets, key bindings and sounds live here.
pub fn exe_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."))
    })
}

pub fn sounds_dir() -> PathBuf {
    exe_dir().join("sounds")
}

/// Per-user directory for browser data.
pub fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("SoundXRouter")
}

/// Path of a file in `sounds/`; `None` when the name would leave that folder.
pub fn sound_path(name: &str) -> Option<PathBuf> {
    let plain = !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':']);
    plain.then(|| sounds_dir().join(name))
}

/// Locks a mutex, ignoring poisoning: the protected data stays usable.
pub fn lock<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The UI sends numbers both as JSON numbers and as `<input>` value strings.
pub fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
    .filter(|n: &f64| n.is_finite())
}

pub fn num_or(v: &Value, default: f64) -> f64 {
    num(v).unwrap_or(default)
}

/// Device id from the UI; empty, null and negative values mean "none".
pub fn device_id(v: &Value) -> Option<u32> {
    num(v).filter(|n| *n >= 0.0).map(|n| n as u32)
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        _ => false,
    }
}

pub fn set_app_user_model_id(id: &str) {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(id));
    }
}

pub fn fatal(message: &str) -> ! {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(message),
            &HSTRING::from("SoundX Router"),
            MB_OK | MB_ICONERROR,
        );
    }
    std::process::exit(1)
}

/// `ShellExecuteW`; returns false when the launch failed or elevation was cancelled.
pub fn shell_execute(verb: &str, target: &str, args: Option<&str>, dir: Option<&Path>) -> bool {
    let args = args.map(HSTRING::from);
    let dir = dir.map(|d| HSTRING::from(d.as_os_str()));
    let rc = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from(verb),
            &HSTRING::from(target),
            args.as_ref().map_or(PCWSTR::null(), |a| PCWSTR(a.as_ptr())),
            dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
            SHOW_WINDOW_CMD(SW_SHOWNORMAL.0),
        )
    };
    rc.0 as isize > 32
}

pub fn open_url(url: &str) -> bool {
    let web = url.starts_with("https://") || url.starts_with("http://");
    web && shell_execute("open", url, None, None)
}

pub fn system_language() -> &'static str {
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x1f => "tr",
        0x01 => "ar",
        0x19 => "ru",
        0x04 => "zh",
        0x11 => "ja",
        0x0d => "he",
        0x0c => "fr",
        0x07 => "de",
        0x0a => "es",
        _ => "en",
    }
}

/// HTTPS client backed by the Windows TLS stack and certificate store.
pub fn http_agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    ureq::Agent::config_builder()
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .redirect_auth_headers(ureq::config::RedirectAuthHeaders::SameHost)
        .user_agent(format!("SoundXRouter/{}", crate::VERSION))
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}
