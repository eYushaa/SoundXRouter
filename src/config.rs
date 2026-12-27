//! `config.json` and `presets.json` next to the executable.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde_json::{json, Map, Value};

use crate::devices::{Device, HOST_API};
use crate::util::{device_id, exe_dir, lock};

static IO: Mutex<()> = Mutex::new(());

pub fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// Writes through a temporary file so that a crash cannot truncate the original.
pub fn write_json(path: &Path, value: &Value) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(value)?)?;
    fs::rename(&tmp, path)
}

fn defaults() -> Map<String, Value> {
    let Value::Object(map) = json!({
        "driver_name": null,
        "driver_index": null,
        "input_name": null,
        "input_id": null,
        "output_name": "CABLE Input (VB-Audio Virtual Cable)",
        "output_id": null,
        "monitor_name": null,
        "monitor_id": null,
        "monitor_enabled": false,
        "monitor_volume": 80,
        "mic_volume": 100,
        "mic_muted": false,
        "volume": 20,
        "active_apps": [],
        "tutorial_completed": false
    }) else {
        unreachable!()
    };
    map
}

fn load_unlocked() -> Map<String, Value> {
    let mut cfg = defaults();
    if let Some(Value::Object(saved)) = read_json(&exe_dir().join("config.json")) {
        cfg.extend(saved);
    }
    cfg
}

pub fn load() -> Value {
    let _guard = lock(&IO);
    Value::Object(load_unlocked())
}

pub fn save(updates: Value) -> Value {
    let _guard = lock(&IO);
    let mut cfg = load_unlocked();
    if let Value::Object(updates) = updates {
        cfg.extend(updates);
    }
    let cfg = Value::Object(cfg);
    if let Err(e) = write_json(&exe_dir().join("config.json"), &cfg) {
        eprintln!("Error saving config.json: {e}");
    }
    cfg
}

/// Versions up to 1.0.4 stored PortAudio driver names, positional device ids and (with MME)
/// device names cut at 31 characters. Convert those once to the current WASAPI devices.
pub fn load_migrated(devices: &[Device]) -> Value {
    let cfg = load();
    if cfg["driver_name"].is_null() || cfg["driver_name"] == HOST_API {
        return cfg;
    }
    let mut updates = json!({
        "driver_name": HOST_API, "driver_index": 0,
        "input_id": null, "output_id": null, "monitor_id": null
    });
    for key in ["input_name", "output_name", "monitor_name"] {
        if let Some(full) = cfg[key].as_str().and_then(|n| full_device_name(n, devices)) {
            updates[key] = json!(full);
        }
    }
    save(updates)
}

fn full_device_name(saved: &str, devices: &[Device]) -> Option<String> {
    if saved.chars().count() < 30 || devices.iter().any(|d| d.name == saved) {
        return None;
    }
    let found = devices.iter().find(|d| d.name.starts_with(saved.trim_end()))?;
    Some(found.name.clone())
}

pub fn load_presets() -> Vec<Value> {
    match read_json(&exe_dir().join("presets.json")) {
        Some(Value::Array(list)) => list,
        _ => Vec::new(),
    }
}

pub fn save_presets(presets: Vec<Value>) -> io::Result<()> {
    write_json(&exe_dir().join("presets.json"), &Value::Array(presets))
}

/// Drops device ids that no longer exist, e.g. from presets saved by older versions.
pub fn sanitize_preset(mut preset: Value, devices: &[Device]) -> Value {
    preset["driver_index"] = json!(0);
    for key in ["input_id", "output_id", "monitor_id"] {
        let id = device_id(&preset[key]);
        let is_none_option = preset[key].as_str() == Some("-1");
        if !is_none_option && !devices.iter().any(|d| Some(d.id) == id) {
            preset[key] = Value::Null;
        }
    }
    preset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: u32, name: &str) -> Device {
        Device { id, endpoint: String::new(), name: name.into(), raw_name: name.into(), render: true, channels: 2 }
    }

    #[test]
    fn expands_names_truncated_by_mme() {
        let devs = [dev(1, "SteelSeries Sonar - Chat (SteelSeries Sonar Virtual Audio Device)")];
        assert_eq!(
            full_device_name("SteelSeries Sonar - Chat (Steel", &devs).as_deref(),
            Some(devs[0].name.as_str())
        );
        assert_eq!(full_device_name("Mikrofon", &devs), None);
    }

    #[test]
    fn preset_keeps_only_known_devices() {
        let p = sanitize_preset(
            json!({"driver_index": 2, "input_id": "-1", "output_id": "7", "monitor_id": "3"}),
            &[dev(7, "x")],
        );
        assert_eq!(p, json!({"driver_index": 0, "input_id": "-1", "output_id": "7", "monitor_id": null}));
    }
}
