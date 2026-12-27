//! Owns the engine and the current routing settings.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::app_mixer::AppMixer;
use crate::decode::{self, Frame, SAMPLE_RATE};
use crate::devices::{self, Device};
use crate::engine::{Engine, EngineConfig, Looped};
use crate::stream::Stream;
use crate::util::{device_id, lock, num_or, sound_path, truthy};

struct State {
    input: Option<u32>,
    output: Option<u32>,
    monitor: Option<u32>,
    monitor_enabled: bool,
    monitor_volume: f32,
    mic_volume: f32,
    mic_muted: bool,
    noise_path: Option<PathBuf>,
    noise_volume: f32,
    engine: Option<Engine>,
    preview: Option<Stream>,
}

pub struct Manager {
    pub apps: Arc<AppMixer>,
    state: Mutex<State>,
}

fn error(message: impl Into<String>) -> Value {
    json!({ "status": "error", "message": message.into() })
}

fn target(devices: &[Device], id: Option<u32>) -> Option<(u32, String)> {
    devices::find(devices, id).map(|d| (d.id, d.endpoint.clone()))
}

impl State {
    fn running(&self) -> bool {
        self.engine.as_ref().is_some_and(Engine::running)
    }

    fn set(&mut self, d: &Value) {
        self.input = device_id(&d["input_id"]);
        self.output = device_id(&d["output_id"]);
        self.monitor = device_id(&d["monitor_id"]);
        self.monitor_enabled = truthy(&d["monitor_enabled"]);
        self.monitor_volume = num_or(&d["monitor_volume"], 100.0) as f32 / 100.0;
        self.noise_path = d["sound"].as_str().and_then(sound_path);
        self.noise_volume = num_or(&d["volume"], 20.0) as f32 / 100.0;
        self.mic_volume = num_or(&d["mic_volume"], 100.0) as f32 / 100.0;
        if !d["mic_muted"].is_null() {
            self.mic_muted = truthy(&d["mic_muted"]);
        }
    }

    /// The playback endpoint to use, picking the virtual cable when nothing is selected.
    fn resolve_output(&mut self, devices: &[Device]) -> Result<(u32, String), String> {
        let selected = match devices::find(devices, self.output) {
            Some(d) => d,
            None if self.output.is_some() => return Err("The selected output device is not available.".into()),
            None => devices::default_virtual_output(devices).ok_or("No output device selected.")?,
        };
        self.output = Some(selected.id);
        let device = devices::resolve_output(devices, selected).ok_or("No valid output device available.")?;
        Ok((device.id, device.endpoint.clone()))
    }

    fn apply_monitor(&mut self, devices: &[Device]) {
        let device = target(devices, self.monitor);
        if let Some(engine) = &mut self.engine {
            engine.set_monitor(self.monitor_enabled, device, self.monitor_volume);
        }
    }

    fn start(&mut self, apps: &Arc<AppMixer>, devices: &[Device], output: (u32, String)) -> Result<(), String> {
        let input = match self.input {
            Some(_) => Some(target(devices, self.input).ok_or("The selected input device is not available.")?),
            None => None,
        };
        self.engine = None;
        self.engine = Some(Engine::start(
            EngineConfig {
                input,
                output,
                noise_path: self.noise_path.clone(),
                noise_volume: self.noise_volume,
                mic_volume: self.mic_volume,
                mic_muted: self.mic_muted,
            },
            apps.clone(),
        )?);
        self.apply_monitor(devices);
        Ok(())
    }
}

impl Manager {
    pub fn new(mic_muted: bool) -> Self {
        Self {
            apps: Arc::default(),
            state: Mutex::new(State {
                input: None,
                output: None,
                monitor: None,
                monitor_enabled: false,
                monitor_volume: 1.0,
                mic_volume: 1.0,
                mic_muted,
                noise_path: None,
                noise_volume: 0.2,
                engine: None,
                preview: None,
            }),
        }
    }

    pub fn running(&self) -> bool {
        lock(&self.state).running()
    }

    pub fn soundx_info(&self, devices: &[Device]) -> Value {
        let (input, output) = {
            let s = lock(&self.state);
            (s.input, s.output)
        };
        devices::soundx_info(devices, input, output)
    }

    pub fn start(&self, d: &Value, devices: &[Device]) -> Value {
        let mut s = lock(&self.state);
        s.preview = None;
        if s.running() {
            return self.apply_locked(&mut s, d, devices, "already_running");
        }
        s.set(d);
        let result = s.resolve_output(devices).and_then(|out| s.start(&self.apps, devices, out));
        match result {
            Ok(()) => json!({ "status": "started" }),
            Err(e) => error(e),
        }
    }

    pub fn stop(&self) -> Value {
        lock(&self.state).engine = None;
        json!({ "status": "stopped" })
    }

    pub fn shutdown(&self) {
        let mut s = lock(&self.state);
        s.preview = None;
        s.engine = None;
    }

    /// Applies new settings to a running engine, restarting it only when a device changed.
    pub fn apply(&self, d: &Value, devices: &[Device]) -> Value {
        self.apply_locked(&mut lock(&self.state), d, devices, "applied")
    }

    fn apply_locked(&self, s: &mut State, d: &Value, devices: &[Device], ok: &str) -> Value {
        let previous_noise = s.noise_path.clone();
        s.set(d);
        if !s.running() {
            return json!({ "status": "saved", "running": false, "restarted": false });
        }
        let output = match s.resolve_output(devices) {
            Ok(output) => output,
            Err(e) => return json!({ "status": "error", "message": e, "running": true, "restarted": false }),
        };
        let engine = s.engine.as_ref().expect("engine is running");
        if s.input != engine.input_id || output.0 != engine.output_id {
            s.preview = None;
            return match s.start(&self.apps, devices, output) {
                Ok(()) => json!({ "status": ok, "running": true, "restarted": true }),
                Err(e) => {
                    s.engine = None;
                    json!({ "status": "error", "message": e, "running": false, "restarted": false })
                }
            };
        }
        engine.shared.noise_volume.set(s.noise_volume);
        engine.shared.mic_volume.set(s.mic_volume);
        engine.shared.mic_muted.store(s.mic_muted, Ordering::Relaxed);
        if s.noise_path != previous_noise {
            engine.set_noise(s.noise_path.as_deref());
        }
        s.apply_monitor(devices);
        json!({ "status": ok, "running": true, "restarted": false })
    }

    pub fn set_noise_volume(&self, percent: f64) {
        let mut s = lock(&self.state);
        s.noise_volume = percent as f32 / 100.0;
        if let Some(e) = &s.engine {
            e.shared.noise_volume.set(s.noise_volume);
        }
    }

    pub fn set_mic_volume(&self, percent: f64) {
        let mut s = lock(&self.state);
        s.mic_volume = percent as f32 / 100.0;
        if let Some(e) = &s.engine {
            e.shared.mic_volume.set(s.mic_volume);
        }
    }

    pub fn set_mic_mute(&self, muted: bool) {
        let mut s = lock(&self.state);
        s.mic_muted = muted;
        if let Some(e) = &s.engine {
            e.shared.mic_muted.store(muted, Ordering::Relaxed);
        }
    }

    pub fn set_monitor(&self, enabled: bool, device: &Value, percent: f64, devices: &[Device]) {
        let mut s = lock(&self.state);
        s.monitor_enabled = enabled;
        s.monitor_volume = percent as f32 / 100.0;
        if !device.is_null() {
            s.monitor = device_id(device);
        }
        s.apply_monitor(devices);
    }

    pub fn levels(&self) -> Value {
        let s = lock(&self.state);
        match s.engine.as_ref().filter(|e| e.running()) {
            Some(e) => {
                let mic = e.shared.mic_level.get();
                json!({
                    "input": mic, "mic": mic, "output": e.shared.output_level.get(),
                    "apps": self.apps.levels(), "is_running": true
                })
            }
            None => json!({ "input": 0.0, "mic": 0.0, "output": 0.0, "apps": {}, "is_running": false }),
        }
    }

    pub fn play_effect(&self, path: &Path, gain: f64) -> Value {
        // Decode without holding the lock so that metering and controls stay responsive.
        let shared = match lock(&self.state).engine.as_ref().filter(|e| e.running()) {
            Some(e) => e.shared.clone(),
            None => return json!({ "status": "not_running" }),
        };
        match decode::load(path) {
            Ok(data) => {
                shared.play_effect(data, gain as f32);
                json!({ "status": "playing" })
            }
            Err(e) => error(e),
        }
    }

    pub fn start_preview(&self, path: &Path, output: Option<u32>, devices: &[Device]) -> Value {
        lock(&self.state).preview = None;
        let mut clip = match decode::load(path) {
            Ok(data) => Looped::new(data),
            Err(e) => return error(format!("Sound file could not be played: {e}")),
        };
        let fill = move |out: &mut [Frame]| {
            clip.mix(out, 1.0);
            true
        };
        match Stream::render(target(devices, output).map(|t| t.1), fill, |_| {}) {
            Ok(stream) => {
                lock(&self.state).preview = Some(stream);
                json!({ "status": "previewing" })
            }
            Err(e) => error(e),
        }
    }

    pub fn stop_preview(&self) -> Value {
        lock(&self.state).preview = None;
        json!({ "status": "stopped" })
    }

    pub fn play_test_tone(&self, output: Option<u32>, devices: &[Device]) -> Value {
        let selected = output.or_else(|| lock(&self.state).output);
        let device = devices::find(devices, selected)
            .or_else(|| devices::default_virtual_output(devices))
            .and_then(|d| devices::resolve_output(devices, d));
        let Some(device) = device else {
            return error("No output device available");
        };
        let chime = chime();
        let mut pos = 0;
        let fill = move |out: &mut [Frame]| {
            for (o, s) in out.iter_mut().zip(&chime[pos..]) {
                *o = [*s, *s];
            }
            pos = (pos + out.len()).min(chime.len());
            pos < chime.len()
        };
        match Stream::render(Some(device.endpoint.clone()), fill, |_| {}) {
            Ok(stream) => {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    drop(stream);
                });
                json!({ "status": "ok", "message": "Test tone sent to Master Output! Check Discord/OBS input meter." })
            }
            Err(e) => error(e),
        }
    }
}

/// Two faded sine notes (C5, E5).
fn chime() -> Vec<f32> {
    const FADE: usize = 120;
    let rate = SAMPLE_RATE as f32;
    let note = |freq: f32, seconds: f32| {
        let len = (rate * seconds) as usize;
        (0..len).map(move |i| {
            let fade = (i.min(len - 1 - i) as f32 / FADE as f32).min(1.0);
            0.35 * fade * (std::f32::consts::TAU * freq * i as f32 / rate).sin()
        })
    };
    note(523.25, 0.18).chain(note(659.25, 0.22)).collect()
}
