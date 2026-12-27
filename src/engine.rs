//! Mixes microphone, applications, ambience and effects into the master output.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::app_mixer::AppMixer;
use crate::decode::{self, Frame};
use crate::stream::{Source, Stream};
use crate::util::lock;

#[derive(Default)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
}

/// Connects streams with independent clocks. Playback starts once `target` frames are
/// buffered; when more than `cap` pile up, the oldest are dropped to bound latency.
pub struct Ring {
    queue: Mutex<(VecDeque<Frame>, bool)>,
    target: usize,
    cap: usize,
}

impl Ring {
    pub fn new(target: usize, cap: usize) -> Self {
        Self { queue: Mutex::new((VecDeque::with_capacity(cap * 2), false)), target, cap }
    }

    pub fn push(&self, frames: &[Frame]) {
        let (queue, _) = &mut *lock(&self.queue);
        queue.extend(frames);
        if queue.len() > self.cap {
            let excess = queue.len() - self.target;
            queue.drain(..excess);
        }
    }

    /// Fills the start of `out` and returns how many frames were available.
    pub fn pull(&self, out: &mut [Frame]) -> usize {
        let (queue, primed) = &mut *lock(&self.queue);
        if !*primed && queue.len() < self.target {
            return 0;
        }
        let count = out.len().min(queue.len());
        for (dst, src) in out.iter_mut().zip(queue.drain(..count)) {
            *dst = src;
        }
        *primed = count == out.len();
        count
    }

    pub fn clear(&self) {
        let (queue, primed) = &mut *lock(&self.queue);
        queue.clear();
        *primed = false;
    }
}

/// Meter value of a block: peak, or scaled RMS for dense material.
fn block_level(frames: &[Frame]) -> f32 {
    if frames.is_empty() {
        return 0.0;
    }
    let (mut peak, mut sum) = (0.0f32, 0.0f32);
    for s in frames.iter().flatten() {
        peak = peak.max(s.abs());
        sum += s * s;
    }
    peak.max((sum / (frames.len() * 2) as f32).sqrt() * 2.2)
}

/// Instant attack, exponential release independent of the block size.
pub fn update_meter(meter: &AtomicF32, frames: &[Frame], gain: f32, block_len: usize) {
    let level = block_level(frames) * gain;
    let released = meter.get() * 0.92f32.powf(block_len as f32 / 256.0);
    let next = level.max(released);
    meter.set(if next < 0.001 { 0.0 } else { next });
}

fn mix_into(out: &mut [Frame], src: &[Frame], gain: f32) {
    for (o, s) in out.iter_mut().zip(src) {
        o[0] += s[0] * gain;
        o[1] += s[1] * gain;
    }
}

/// Endless playback of a clip.
pub struct Looped {
    data: Arc<Vec<Frame>>,
    pos: usize,
}

impl Looped {
    pub fn new(data: Arc<Vec<Frame>>) -> Self {
        Self { data, pos: 0 }
    }

    pub fn mix(&mut self, out: &mut [Frame], gain: f32) {
        if self.data.is_empty() {
            return;
        }
        let mut done = 0;
        while done < out.len() {
            let take = (out.len() - done).min(self.data.len() - self.pos);
            mix_into(&mut out[done..done + take], &self.data[self.pos..self.pos + take], gain);
            done += take;
            self.pos = (self.pos + take) % self.data.len();
        }
    }
}

struct Effect {
    data: Arc<Vec<Frame>>,
    pos: usize,
    gain: f32,
}

/// State shared between the API and the audio threads.
pub struct Shared {
    running: AtomicBool,
    pub noise_volume: AtomicF32,
    pub mic_volume: AtomicF32,
    pub mic_muted: AtomicBool,
    monitoring: AtomicBool,
    monitor_volume: AtomicF32,
    pub mic_level: AtomicF32,
    pub output_level: AtomicF32,
    noise: Mutex<Option<Looped>>,
    effects: Mutex<Vec<Effect>>,
    mic: Ring,
    monitor: Ring,
}

impl Shared {
    fn process(&self, apps: &AppMixer, out: &mut [Frame], scratch: &mut Vec<Frame>) {
        scratch.clear();
        scratch.resize(out.len(), [0.0; 2]);

        let count = self.mic.pull(scratch);
        let mic_gain = if self.mic_muted.load(Ordering::Relaxed) { 0.0 } else { self.mic_volume.get() };
        mix_into(out, &scratch[..count], mic_gain);
        update_meter(&self.mic_level, &scratch[..count], mic_gain, out.len());

        apps.mix(out, scratch);

        let noise_gain = self.noise_volume.get();
        if noise_gain > 0.001 {
            if let Some(noise) = lock(&self.noise).as_mut() {
                noise.mix(out, noise_gain);
            }
        }

        lock(&self.effects).retain_mut(|fx| {
            let end = (fx.pos + out.len()).min(fx.data.len());
            mix_into(out, &fx.data[fx.pos..end], fx.gain);
            fx.pos = end;
            end < fx.data.len()
        });

        for s in out.iter_mut().flatten() {
            *s = s.clamp(-1.0, 1.0);
        }
        update_meter(&self.output_level, out, 1.0, out.len());
        if self.monitoring.load(Ordering::Relaxed) {
            self.monitor.push(out);
        }
    }
}

#[derive(Clone)]
pub struct EngineConfig {
    pub input: Option<(u32, String)>,
    pub output: (u32, String),
    pub noise_path: Option<std::path::PathBuf>,
    pub noise_volume: f32,
    pub mic_volume: f32,
    pub mic_muted: bool,
}

pub struct Engine {
    pub shared: Arc<Shared>,
    pub input_id: Option<u32>,
    pub output_id: u32,
    apps: Arc<AppMixer>,
    monitor: Option<(u32, Stream)>,
    // Dropped in order: output first, then the microphone feeding it.
    _output: Stream,
    _input: Option<Stream>,
}

impl Engine {
    pub fn start(cfg: EngineConfig, apps: Arc<AppMixer>) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            running: AtomicBool::new(true),
            noise_volume: AtomicF32::new(cfg.noise_volume),
            mic_volume: AtomicF32::new(cfg.mic_volume),
            mic_muted: AtomicBool::new(cfg.mic_muted),
            monitoring: AtomicBool::new(false),
            monitor_volume: AtomicF32::new(1.0),
            mic_level: AtomicF32::default(),
            output_level: AtomicF32::default(),
            noise: Mutex::new(None),
            effects: Mutex::new(Vec::new()),
            mic: Ring::new(480, 2400),
            monitor: Ring::new(960, 3840),
        });
        load_noise(&shared, cfg.noise_path.as_deref());

        let input = match &cfg.input {
            Some((_, endpoint)) => {
                let s = shared.clone();
                let sink = move |frames: &[Frame]| s.mic.push(frames);
                Some(Stream::capture(Source::Device(endpoint.clone()), sink)?)
            }
            None => None,
        };

        apps.start_all();
        let (s, mixer) = (shared.clone(), apps.clone());
        let mut scratch = Vec::new();
        let on_exit = shared.clone();
        let output = Stream::render(
            Some(cfg.output.1),
            move |out| {
                s.process(&mixer, out, &mut scratch);
                true
            },
            move |err| {
                if let Some(e) = err {
                    eprintln!("Master output stopped: {e}");
                }
                on_exit.running.store(false, Ordering::Relaxed);
            },
        )
        .inspect_err(|_| apps.stop_all())?;

        Ok(Engine {
            shared,
            input_id: cfg.input.map(|i| i.0),
            output_id: cfg.output.0,
            apps,
            monitor: None,
            _output: output,
            _input: input,
        })
    }

    /// False once the output device failed or was unplugged.
    pub fn running(&self) -> bool {
        self.shared.running.load(Ordering::Relaxed)
    }

    pub fn set_noise(&self, path: Option<&Path>) {
        load_noise(&self.shared, path);
    }

    pub fn set_monitor(&mut self, enabled: bool, device: Option<(u32, String)>, volume: f32) {
        self.shared.monitor_volume.set(volume);
        let Some((id, endpoint)) = device.filter(|_| enabled) else {
            self.shared.monitoring.store(false, Ordering::Relaxed);
            self.monitor = None;
            return;
        };
        if self.monitor.as_ref().is_some_and(|(current, _)| *current == id) {
            return;
        }
        self.monitor = None;
        self.shared.monitor.clear();
        let s = self.shared.clone();
        let fill = move |out: &mut [Frame]| {
            s.monitor.pull(out);
            let gain = s.monitor_volume.get();
            for v in out.iter_mut().flatten() {
                *v = (*v * gain).clamp(-1.0, 1.0);
            }
            true
        };
        match Stream::render(Some(endpoint), fill, |_| {}) {
            Ok(stream) => {
                self.monitor = Some((id, stream));
                self.shared.monitoring.store(true, Ordering::Relaxed);
            }
            Err(e) => {
                eprintln!("Error starting monitor stream: {e}");
                self.shared.monitoring.store(false, Ordering::Relaxed);
            }
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.apps.stop_all();
    }
}

impl Shared {
    pub fn play_effect(&self, data: Arc<Vec<Frame>>, gain: f32) {
        lock(&self.effects).push(Effect { data, pos: 0, gain });
    }
}

fn load_noise(shared: &Shared, path: Option<&Path>) {
    let noise = path.and_then(|p| match decode::load(p) {
        Ok(data) => Some(Looped::new(data)),
        Err(e) => {
            eprintln!("Error loading {}: {e}", p.display());
            None
        }
    });
    *lock(&shared.noise) = noise;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_primes_and_bounds_latency() {
        let ring = Ring::new(4, 8);
        let mut out = [[0.0; 2]; 2];
        ring.push(&[[1.0; 2]; 3]);
        assert_eq!(ring.pull(&mut out), 0);
        ring.push(&[[2.0; 2]; 1]);
        assert_eq!(ring.pull(&mut out), 2);
        assert_eq!(out[0], [1.0; 2]);
        ring.push(&[[3.0; 2]; 20]);
        let mut out = [[0.0; 2]; 10];
        assert_eq!(ring.pull(&mut out), 4);
        assert_eq!(ring.pull(&mut out), 0);
    }

    #[test]
    fn loop_wraps_around() {
        let mut l = Looped::new(Arc::new(vec![[1.0; 2], [2.0; 2], [3.0; 2]]));
        let mut out = [[0.0; 2]; 7];
        l.mix(&mut out, 2.0);
        assert_eq!(out.map(|f| f[0]), [2.0, 4.0, 6.0, 2.0, 4.0, 6.0, 2.0]);
    }

    #[test]
    fn meter_attacks_instantly_and_releases_to_zero() {
        let m = AtomicF32::default();
        update_meter(&m, &[[0.5, 0.1]; 256], 1.0, 256);
        assert!(m.get() >= 0.5);
        for _ in 0..200 {
            update_meter(&m, &[], 1.0, 256);
        }
        assert_eq!(m.get(), 0.0);
    }
}
