//! Audio endpoint discovery, virtual cable detection and routing hints.

use serde_json::{json, Value};
use wasapi::{DeviceEnumerator, Direction};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_SET_VALUE};
use winreg::RegKey;

pub const HOST_API: &str = "Windows WASAPI";
const CABLE_OUT: &str = "CABLE Output (VB-Audio Virtual Cable)";
const CABLE_IN: &str = "CABLE Input (VB-Audio Virtual Cable)";

const MMDEVICES: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio";
const FRIENDLY_NAME: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";
const INTERFACE_NAME: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},6";

#[derive(Clone, Debug)]
pub struct Device {
    /// Hash of the endpoint id, so it survives restarts and device changes.
    pub id: u32,
    pub endpoint: String,
    pub name: String,
    pub raw_name: String,
    pub render: bool,
    pub channels: u16,
}

impl Device {
    fn low(&self) -> String {
        self.raw_name.to_lowercase()
    }

    pub fn json(&self) -> Value {
        let low = self.low();
        json!({
            "id": self.id,
            "name": self.name,
            "raw_name": self.raw_name,
            "api": HOST_API,
            "inputs": if self.render { 0 } else { self.channels },
            "outputs": if self.render { self.channels } else { 0 },
            "is_soundx": low.contains("soundx") || low.contains("cable")
        })
    }
}

/// FNV-1a, limited to 31 bits so the id is a positive integer everywhere.
fn stable_id(endpoint: &str) -> u32 {
    let hash = endpoint.bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ b as u32).wrapping_mul(0x0100_0193)
    });
    hash & 0x7fff_ffff
}

fn clean_name(raw: &str) -> String {
    let low = raw.to_lowercase();
    if low.starts_with("cable output") {
        CABLE_OUT.into()
    } else if low.starts_with("cable input") {
        CABLE_IN.into()
    } else {
        raw.into()
    }
}

/// Active endpoints, playback devices first and the Windows default at the top of each group.
pub fn list() -> Vec<Device> {
    let mut devices = Vec::new();
    let Ok(enumerator) = DeviceEnumerator::new() else {
        return devices;
    };
    for (direction, render) in [(Direction::Render, true), (Direction::Capture, false)] {
        let default = enumerator
            .get_default_device(direction)
            .and_then(|d| d.get_id())
            .unwrap_or_default();
        let Ok(collection) = enumerator.get_device_collection(direction) else {
            continue;
        };
        let mut group: Vec<Device> = collection
            .into_iter()
            .flatten()
            .filter_map(|d| {
                let endpoint = d.get_id().ok()?;
                let raw_name = d.get_friendlyname().ok()?;
                let channels = d.get_device_format().map_or(2, |f| f.get_nchannels());
                Some(Device {
                    id: stable_id(&endpoint),
                    name: clean_name(&raw_name),
                    endpoint,
                    raw_name,
                    render,
                    channels,
                })
            })
            .collect();
        group.sort_by_key(|d| d.endpoint != default);
        devices.extend(group);
    }
    devices
}

pub fn find(devices: &[Device], id: Option<u32>) -> Option<&Device> {
    devices.iter().find(|d| Some(d.id) == id)
}

/// The preferred virtual playback device ("CABLE Input").
pub fn default_virtual_output(devices: &[Device]) -> Option<&Device> {
    let find = |needle: &str| devices.iter().find(|d| d.render && d.low().contains(needle));
    find("cable input").or_else(|| find("soundx router"))
}

/// The UI lets users pick the virtual *microphone* as output; map it to its playback side.
pub fn resolve_output<'a>(devices: &'a [Device], target: &'a Device) -> Option<&'a Device> {
    if target.render {
        return Some(target);
    }
    let low = target.low();
    let find = |needle: &str| devices.iter().find(|d| d.render && d.low().contains(needle));
    let paired = if low.contains("sonar") {
        find("sonar - chat").or_else(|| find("sonar"))
    } else if low.contains("cable") {
        find("cable input")
    } else if low.contains("voicemod") {
        find("voicemod")
    } else {
        None
    };
    paired
        .or_else(|| find("virtual"))
        .or_else(|| find("cable"))
        .or_else(|| find("sonar"))
        .or_else(|| devices.iter().find(|d| d.render))
}

struct Endpoint {
    guid: String,
    friendly: String,
    interface: String,
}

fn registry_endpoints(category: &str) -> Vec<Endpoint> {
    let Ok(root) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(format!(r"{MMDEVICES}\{category}")) else {
        return Vec::new();
    };
    root.enum_keys()
        .flatten()
        .filter_map(|guid| {
            let props = root.open_subkey(format!(r"{guid}\Properties")).ok()?;
            Some(Endpoint {
                friendly: props.get_value(FRIENDLY_NAME).unwrap_or_default(),
                interface: props.get_value(INTERFACE_NAME).unwrap_or_default(),
                guid,
            })
        })
        .collect()
}

fn set_endpoint_name(category: &str, guid: &str, name: &str, interface: Option<&str>) -> std::io::Result<()> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(format!(r"{MMDEVICES}\{category}\{guid}\Properties"), KEY_SET_VALUE)?;
    key.set_value(FRIENDLY_NAME, &name)?;
    if let Some(interface) = interface {
        key.set_value(INTERFACE_NAME, &interface)?;
    }
    Ok(())
}

/// Restores the standard VB-Cable and Sonar names that very old versions replaced.
pub fn ensure_standard_names() -> Value {
    let mut updated = false;
    for (category, cable, sonar) in [
        ("Capture", "CABLE Output", "SteelSeries Sonar - Microphone"),
        ("Render", "CABLE Input", "SteelSeries Sonar - Chat"),
    ] {
        for ep in registry_endpoints(category) {
            let (friendly, interface) = (ep.friendly.to_lowercase(), ep.interface.to_lowercase());
            if interface.contains("sonar") {
                if friendly.contains("soundx") {
                    let _ = set_endpoint_name(category, &ep.guid, sonar, None);
                }
                continue;
            }
            let is_cable = ["vb-audio", "vbaudio"].iter().any(|t| interface.contains(t))
                || friendly.contains("cable")
                || friendly.contains("soundx");
            if !is_cable || friendly.contains("sonar") || ep.friendly == cable {
                continue;
            }
            match set_endpoint_name(category, &ep.guid, cable, Some("VB-Audio Virtual Cable")) {
                Ok(()) => updated = true,
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    return json!({
                        "status": "permission_denied",
                        "message": "Windows Administrator permission required to rename endpoints in registry."
                    });
                }
                Err(e) => eprintln!("Could not update endpoint {}: {e}", ep.guid),
            }
        }
    }
    json!({
        "status": if updated { "ok" } else { "info" },
        "updated": updated,
        "message": "VB-Audio Virtual Cable standart adları doğrulandı (CABLE Output / CABLE Input)."
    })
}

fn cable_in_registry() -> bool {
    ["Capture", "Render"].iter().any(|category| {
        registry_endpoints(category).iter().any(|ep| {
            let text = format!("{} {}", ep.friendly, ep.interface).to_lowercase();
            !text.contains("sonar")
                && ["vb-audio", "vbaudio", "cable input", "cable output"].iter().any(|t| text.contains(t))
        })
    })
}

/// Kind of virtual device, or `None` for physical hardware.
fn virtual_kind(low: &str, render: bool) -> Option<&'static str> {
    if low.contains("soundx router") {
        Some("soundx")
    } else if low.contains(if render { "cable input" } else { "cable output" }) {
        Some("vbcable")
    } else if low.contains("sonar") {
        Some("sonar")
    } else {
        ["cable input", "cable output", "cable-a", "cable-b", "hi-fi cable", "voicemeeter", "virtual audio cable", "line 1"]
            .iter()
            .any(|t| low.contains(t))
            .then_some("other")
    }
}

pub fn soundx_info(devices: &[Device], input: Option<u32>, output: Option<u32>) -> Value {
    let virtuals: Vec<(&Device, &str)> = devices
        .iter()
        .filter_map(|d| Some((d, virtual_kind(&d.low(), d.render)?)))
        .collect();
    let has = |needles: &[&str]| devices.iter().any(|d| needles.iter().any(|n| d.low().contains(n)));

    let recommended = ["soundx", "vbcable", "sonar", "other"]
        .iter()
        .find_map(|kind| virtuals.iter().find(|(d, k)| d.render && k == kind));
    let recommended_name = recommended.map(|(d, _)| d.raw_name.clone());
    let render_count = virtuals.iter().filter(|(d, _)| d.render).count();
    let has_virtual = !virtuals.is_empty();
    let has_vbcable = has(&["cable input", "cable output", "soundx router in", "soundx router out"]);

    let find_id = |render: bool, needle: &str| {
        devices.iter().find(|d| d.render == render && d.low().contains(needle)).map(|d| d.id)
    };
    let cable_in = find_id(true, "cable input");
    let cable_out = find_id(false, "cable output");

    let in_name = find(devices, input).map(|d| d.name.to_lowercase()).unwrap_or_default();
    let out_device = find(devices, output);
    let out_name = out_device.map(|d| d.name.to_lowercase()).unwrap_or_default();
    let is_loop = (in_name.contains("cable output") && out_name.contains("cable input"))
        || ((in_name.contains("soundx router out") || in_name.contains("vb-cable"))
            && (out_name.contains("soundx router in") || out_name.contains("vb-cable")));

    let voice_changer = ["cable output", "voicemod", "vb-cable"].iter().any(|t| in_name.contains(t));

    json!({
        "scan": {
            "has_virtual_devices": has_virtual,
            "has_soundx_custom": has(&["soundx router"]),
            "has_vbcable": has_vbcable,
            "vbcable_in_registry": cable_in_registry(),
            "has_sonar": has(&["sonar"]),
            "recommended_master_output": recommended.map(|(d, kind)| json!({
                "id": d.id, "name": d.raw_name, "api": HOST_API, "type": kind
            })),
            "discord_mic_name": CABLE_OUT,
            "virtual_render_count": render_count,
            "virtual_capture_count": virtuals.len() - render_count
        },
        "device_ids": {
            "soundx_output_id": cable_in.or_else(|| find_id(true, "soundx router")),
            "soundx_input_id": cable_out.or_else(|| find_id(false, "soundx router")),
            "vbcable_output_id": cable_out,
            "cable_input_id": cable_in
        },
        "instructions": {
            "has_virtual_devices": has_virtual,
            "is_using_voice_changer": voice_changer,
            "is_loop_hazard": is_loop,
            "discord_mic": CABLE_OUT,
            "master_out_name": out_device.map(|d| d.name.clone()).or(recommended_name).unwrap_or(CABLE_IN.into()),
            "vbcable_installed": has_vbcable,
            "vbcable_download_url": "https://vb-audio.com/Cable/"
        },
        "has_virtual_devices": has_virtual,
        "registered": has_virtual
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: u32, name: &str, render: bool) -> Device {
        Device { id, endpoint: name.into(), name: clean_name(name), raw_name: name.into(), render, channels: 2 }
    }

    fn sample() -> Vec<Device> {
        vec![
            dev(1, "Speakers (USB)", true),
            dev(2, "SteelSeries Sonar - Gaming", true),
            dev(3, "SteelSeries Sonar - Chat", true),
            dev(4, "CABLE Input (VB-Audio Virtual Cable)", true),
            dev(5, "Microphone (USB)", false),
            dev(6, "SteelSeries Sonar - Microphone", false),
            dev(7, "CABLE Output (VB-Audio Virtual Cable)", false),
        ]
    }

    #[test]
    fn capture_targets_map_to_their_playback_side() {
        let d = sample();
        let resolve = |i: usize| resolve_output(&d, &d[i]).unwrap().id;
        assert_eq!(resolve(0), 1);
        assert_eq!(resolve(5), 3);
        assert_eq!(resolve(6), 4);
    }

    #[test]
    fn info_detects_cable_and_loop() {
        let d = sample();
        let info = soundx_info(&d, Some(7), Some(4));
        assert_eq!(info["scan"]["has_vbcable"], true);
        assert_eq!(info["scan"]["recommended_master_output"]["id"], 4);
        assert_eq!(info["instructions"]["is_loop_hazard"], true);
        assert_eq!(soundx_info(&d, Some(5), Some(4))["instructions"]["is_loop_hazard"], false);
    }

    #[test]
    fn ids_are_stable() {
        assert_eq!(stable_id("{0.0.0.00000000}.{abc}"), stable_id("{0.0.0.00000000}.{abc}"));
        assert_ne!(stable_id("a"), stable_id("b"));
    }
}
