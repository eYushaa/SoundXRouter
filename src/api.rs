//! Local API used by the UI, served in-process over the WebView's custom protocol.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use serde_json::{json, Value};
use wry::http::{Request, Response};
use wry::RequestAsyncResponder;

use crate::config;
use crate::devices::{self, Device};
use crate::hotkeys::Hotkeys;
use crate::manager::Manager;
use crate::util::{self, device_id, lock, num_or, sound_path, truthy};
use crate::{assets, send_event, vbcable, UserEvent};

type Reply = (u16, &'static str, Vec<u8>);
type Job = (Request<Vec<u8>>, RequestAsyncResponder);

/// Runs requests off the UI thread. Each lane is ordered, so slider updates cannot overtake
/// each other; meters and window controls get their own lane to stay responsive.
pub struct Dispatcher {
    fast: Mutex<mpsc::Sender<Job>>,
    main: Mutex<mpsc::Sender<Job>>,
}

impl Dispatcher {
    pub fn new(app: Arc<App>) -> Self {
        let lane = || {
            let (tx, rx) = mpsc::channel::<Job>();
            let app = app.clone();
            thread::spawn(move || {
                let _ = wasapi::initialize_mta();
                for (request, responder) in rx {
                    let (status, mime, body) = catch_unwind(AssertUnwindSafe(|| app.serve(&request)))
                        .unwrap_or_else(|_| json_reply(500, &json!({"status": "error", "message": "Internal Server Error"})));
                    let response = Response::builder()
                        .status(status)
                        .header("Content-Type", mime)
                        .header("Cache-Control", "no-store")
                        .body(body)
                        .expect("static headers are valid");
                    responder.respond(response);
                }
            });
            Mutex::new(tx)
        };
        Self { fast: lane(), main: lane() }
    }

    pub fn dispatch(&self, request: Request<Vec<u8>>, responder: RequestAsyncResponder) {
        let path = request.uri().path();
        let fast = !path.starts_with("/api/")
            || path == "/api/meters"
            || path.starts_with("/api/window/")
            || path.starts_with("/api/updater/");
        let _ = lock(if fast { &self.fast } else { &self.main }).send((request, responder));
    }
}

fn json_reply(status: u16, value: &Value) -> Reply {
    (status, "application/json", value.to_string().into_bytes())
}

fn ok() -> (u16, Value) {
    (200, json!({ "status": "ok" }))
}

fn bad_request(message: &str) -> (u16, Value) {
    (400, json!({ "status": "error", "message": message }))
}

pub struct App {
    manager: Arc<Manager>,
    hotkeys: Hotkeys,
}

impl App {
    pub fn new() -> Self {
        devices::ensure_standard_names();
        let manager = Arc::new(Manager::new(truthy(&config::load()["mic_muted"])));
        let for_hotkeys = manager.clone();
        let hotkeys = Hotkeys::new(move |sound| {
            if let Some(path) = sound_path(sound) {
                for_hotkeys.play_effect(&path, 1.0);
            }
        });
        Self { manager, hotkeys }
    }

    pub fn shutdown(&self) {
        self.manager.shutdown();
    }

    fn serve(&self, request: &Request<Vec<u8>>) -> Reply {
        let path = request.uri().path();
        if path == "/" {
            return (200, "text/html; charset=utf-8", assets::index().into_bytes());
        }
        if let Some(name) = path.strip_prefix("/static/") {
            #[cfg(has_updater)]
            if name == "updater.js" {
                return (200, "text/javascript; charset=utf-8", crate::updater::UI.into());
            }
            return match assets::get(name) {
                Some((mime, data)) => (200, mime, data.to_vec()),
                None => json_reply(404, &json!({"status": "error", "message": "Not Found"})),
            };
        }
        let body = serde_json::from_slice(request.body()).unwrap_or(Value::Null);
        let (status, value) = self.handle(path, &body);
        json_reply(status, &value)
    }

    fn save_apps(&self) {
        let apps: Vec<Value> = self
            .manager
            .apps
            .states()
            .iter()
            .map(|s| json!({"name": s["name"], "raw_name": s["raw_name"], "volume": s["volume"], "muted": s["muted"]}))
            .collect();
        config::save(json!({ "active_apps": apps }));
    }

    fn save_routing(&self, d: &Value, devices: &[Device]) {
        let name = |key: &str| devices::find(devices, device_id(&d[key])).map(|dev| dev.name.clone());
        let mut update = json!({
            "input_id": d["input_id"], "input_name": name("input_id"),
            "output_id": d["output_id"], "output_name": name("output_id"),
            "monitor_id": d["monitor_id"], "monitor_name": name("monitor_id"),
            "monitor_enabled": truthy(&d["monitor_enabled"]),
            "monitor_volume": num_or(&d["monitor_volume"], 100.0),
            "volume": num_or(&d["volume"], 20.0),
            "mic_volume": num_or(&d["mic_volume"], 100.0)
        });
        if !d["mic_muted"].is_null() {
            update["mic_muted"] = json!(truthy(&d["mic_muted"]));
        }
        config::save(update);
    }

    fn handle(&self, path: &str, d: &Value) -> (u16, Value) {
        let m = &self.manager;
        let pid = || num_or(&d["pid"], 0.0) as u32;
        match path {
            "/api/version" => (200, json!({ "version": format!("V{}", crate::VERSION) })),
            "/api/init" => (200, self.init()),
            "/api/config/get" => (200, config::load()),
            "/api/config/save" => (200, json!({ "status": "ok", "config": config::save(d.clone()) })),
            "/api/open_url" => {
                util::open_url(d["url"].as_str().unwrap_or(""));
                ok()
            }

            "/api/start" => {
                let devices = devices::list();
                let result = m.start(d, &devices);
                self.save_routing(d, &devices);
                (200, result)
            }
            "/api/stop" => (200, m.stop()),
            "/api/routing/apply" => {
                let devices = devices::list();
                let result = m.apply(d, &devices);
                self.save_routing(d, &devices);
                (200, result)
            }
            "/api/routing/test_tone" => (200, m.play_test_tone(device_id(&d["output_id"]), &devices::list())),
            "/api/routing/info" => (200, m.soundx_info(&devices::list())),
            "/api/status" => {
                let running = m.running();
                (200, json!({ "status": if running { "running" } else { "stopped" }, "is_running": running }))
            }
            "/api/meters" => (200, m.levels()),

            "/api/update_volume" => {
                let volume = num_or(&d["volume"], 20.0);
                m.set_noise_volume(volume);
                config::save(json!({ "volume": volume }));
                ok()
            }
            "/api/mic/volume" => {
                let volume = num_or(&d["volume"], 100.0);
                m.set_mic_volume(volume);
                config::save(json!({ "mic_volume": volume }));
                ok()
            }
            "/api/mic/mute" => {
                let muted = truthy(&d["muted"]);
                m.set_mic_mute(muted);
                config::save(json!({ "mic_muted": muted }));
                ok()
            }
            "/api/monitor/set" => {
                let devices = devices::list();
                let (enabled, volume) = (truthy(&d["enabled"]), num_or(&d["volume"], 100.0));
                m.set_monitor(enabled, &d["device_id"], volume, &devices);
                config::save(json!({
                    "monitor_enabled": enabled,
                    "monitor_id": d["device_id"],
                    "monitor_name": devices::find(&devices, device_id(&d["device_id"])).map(|dev| dev.name.clone()),
                    "monitor_volume": volume
                }));
                ok()
            }

            "/api/apps/available" => (200, json!(m.apps.available())),
            "/api/apps/states" => (200, json!(m.apps.states())),
            "/api/apps/add" => {
                let pid = pid();
                if pid == 0 {
                    return bad_request("Invalid process");
                }
                let fallback = format!("Process_{pid}");
                m.apps.add(
                    pid,
                    d["name"].as_str().unwrap_or(&fallback),
                    d["raw_name"].as_str().unwrap_or(""),
                    num_or(&d["volume"], 1.0),
                    false,
                    m.running(),
                );
                self.save_apps();
                (200, json!({ "status": "ok", "apps": m.apps.states() }))
            }
            "/api/apps/remove" => {
                m.apps.remove(pid());
                self.save_apps();
                (200, json!({ "status": "ok", "apps": m.apps.states() }))
            }
            "/api/apps/volume" => {
                m.apps.set_volume(pid(), num_or(&d["volume"], 1.0));
                self.save_apps();
                ok()
            }
            "/api/apps/mute" => {
                m.apps.set_muted(pid(), truthy(&d["muted"]));
                self.save_apps();
                ok()
            }

            "/api/soundx/register" => (200, devices::ensure_standard_names()),
            "/api/open_sound_control_panel" => {
                util::shell_execute("open", "control.exe", Some("mmsys.cpl,,0"), None);
                ok()
            }
            "/api/vbcable/install" => (200, vbcable::install()),
            "/api/vbcable/status" => {
                devices::ensure_standard_names();
                let devices = devices::list();
                let info = m.soundx_info(&devices);
                let installed = truthy(&info["scan"]["has_vbcable"]);
                if installed {
                    vbcable::mark_installed();
                }
                (200, json!({
                    "vbcable_installed": installed,
                    "vbcable_in_registry": info["scan"]["vbcable_in_registry"],
                    "has_virtual_devices": info["has_virtual_devices"],
                    "install_state": vbcable::status(),
                    "soundx_info": info,
                    "devices": devices.iter().map(Device::json).collect::<Vec<_>>(),
                    "host_apis": [devices::HOST_API]
                }))
            }

            "/api/sounds" => (200, json!(sound_files())),
            "/api/open_folder" => {
                let dir = util::sounds_dir();
                let _ = std::fs::create_dir_all(&dir);
                util::shell_execute("open", &dir.to_string_lossy(), None, None);
                ok()
            }
            "/api/preview/start" => match d["sound"].as_str().and_then(sound_path) {
                Some(path) => (200, m.start_preview(&path, device_id(&d["output_id"]), &devices::list())),
                None => bad_request("No sound specified"),
            },
            "/api/preview/stop" => (200, m.stop_preview()),
            "/api/play_effect" => match d["sound"].as_str().and_then(sound_path) {
                Some(path) => (200, m.play_effect(&path, num_or(&d["volume"], 1.0))),
                None => bad_request("No sound specified"),
            },

            "/api/presets" => (200, json!(config::load_presets())),
            "/api/presets/save" => {
                if !truthy(&d["name"]) {
                    return bad_request("Preset name required");
                }
                let mut presets = config::load_presets();
                presets.retain(|p| p["name"] != d["name"]);
                presets.push(d.clone());
                match config::save_presets(presets) {
                    Ok(()) => (200, json!({ "status": "saved" })),
                    Err(e) => (500, json!({ "status": "error", "message": e.to_string() })),
                }
            }
            "/api/presets/load" => match config::load_presets().into_iter().find(|p| p["name"] == d["name"]) {
                Some(p) => (200, json!({ "status": "ok", "preset": config::sanitize_preset(p, &devices::list()) })),
                None => (404, json!({ "status": "error", "message": "Preset not found" })),
            },

            "/api/bindings" => (200, self.hotkeys.all()),
            "/api/bindings/set" => match (d["key"].as_str(), d["sound"].as_str()) {
                (Some(key), Some(sound)) if !key.is_empty() && !sound.is_empty() => {
                    self.hotkeys.set(key, sound);
                    ok()
                }
                _ => bad_request("Key and sound required"),
            },
            "/api/bindings/remove" => {
                self.hotkeys.remove(d["key"].as_str().unwrap_or(""));
                ok()
            }

            "/api/window/minimize" => {
                send_event(UserEvent::Minimize);
                ok()
            }
            "/api/window/close" => {
                send_event(UserEvent::Close);
                ok()
            }

            #[cfg(has_updater)]
            _ if path.starts_with("/api/updater/") => crate::updater::handle(path),
            _ => (404, json!({ "status": "error", "message": "Endpoint Not Found" })),
        }
    }

    fn init(&self) -> Value {
        let m = &self.manager;
        let devices = devices::list();
        let cfg = config::load_migrated(&devices);
        if let Some(saved) = cfg["active_apps"].as_array().filter(|a| !a.is_empty()) {
            if m.apps.is_empty() {
                m.apps.restore(saved, m.running());
            }
        }
        json!({
            "system_lang": util::system_language(),
            "host_apis": [devices::HOST_API],
            "devices": devices.iter().map(Device::json).collect::<Vec<_>>(),
            "sounds": sound_files(),
            "soundx_info": m.soundx_info(&devices),
            "app_states": m.apps.states(),
            "available_apps": m.apps.available(),
            "is_running": m.running(),
            "config": cfg
        })
    }
}

fn sound_files() -> Vec<String> {
    let dir = util::sounds_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            let low = n.to_lowercase();
            [".mp3", ".wav", ".flac", ".ogg"].iter().any(|ext| low.ends_with(ext))
        })
        .collect();
    files.sort_by_key(|n| n.to_lowercase());
    files
}
