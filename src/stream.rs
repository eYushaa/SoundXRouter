//! WASAPI shared-mode streams. Everything runs at 48 kHz stereo float; Windows converts
//! to and from the device format.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};

use wasapi::{AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};
use windows::core::w;
use windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW;

use crate::decode::{Frame, SAMPLE_RATE};

type Res<T> = Result<T, Box<dyn std::error::Error>>;
const FRAME_BYTES: usize = 8;
const MODE: StreamMode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };

pub enum Source {
    Device(String),
    /// Loopback of one process and its children.
    Process(u32),
}

/// A running stream thread; stops and joins on drop.
pub struct Stream {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Stream {
    /// Plays what `fill` produces until dropped or until `fill` returns false.
    /// `None` selects the default device. `on_exit` receives a mid-stream error.
    pub fn render(
        endpoint: Option<String>,
        mut fill: impl FnMut(&mut [Frame]) -> bool + Send + 'static,
        on_exit: impl FnOnce(Option<String>) + Send + 'static,
    ) -> Result<Self, String> {
        Self::spawn(on_exit, move |stop, ready| render_loop(endpoint, &mut fill, stop, ready))
    }

    pub fn capture(source: Source, mut sink: impl FnMut(&[Frame]) + Send + 'static) -> Result<Self, String> {
        let on_exit = |err: Option<String>| {
            if let Some(e) = err {
                eprintln!("Capture stream ended: {e}");
            }
        };
        Self::spawn(on_exit, move |stop, ready| capture_loop(source, &mut sink, stop, ready))
    }

    fn spawn(
        on_exit: impl FnOnce(Option<String>) + Send + 'static,
        body: impl FnOnce(&AtomicBool, &mpsc::Sender<Result<(), String>>) -> Res<()> + Send + 'static,
    ) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let _ = wasapi::initialize_mta();
            let mut task = 0;
            let _ = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task) };
            let err = body(&flag, &tx).err().map(|e| e.to_string());
            // Only the first message is read: this one reports errors before the stream started.
            let _ = tx.send(Err(err.clone().unwrap_or_default()));
            on_exit(err);
        });
        let stream = Stream { stop, thread: Some(thread) };
        rx.recv().map_err(|e| e.to_string())??;
        Ok(stream)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn format() -> WaveFormat {
    WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE as usize, 2, None)
}

fn render_loop(
    endpoint: Option<String>,
    fill: &mut dyn FnMut(&mut [Frame]) -> bool,
    stop: &AtomicBool,
    ready: &mpsc::Sender<Result<(), String>>,
) -> Res<()> {
    let enumerator = DeviceEnumerator::new()?;
    let device = match endpoint {
        Some(id) => enumerator.get_device(&id)?,
        None => enumerator.get_default_device(Direction::Render)?,
    };
    let mut client = device.get_iaudioclient()?;
    client.initialize_client(&format(), Direction::Render, MODE, None)?;
    let event = client.set_get_eventhandle()?;
    let render = client.get_audiorenderclient()?;
    let mut frames: Vec<Frame> = vec![[0.0; 2]; client.get_buffer_size()? as usize];
    let mut bytes: Vec<u8> = Vec::with_capacity(frames.len() * FRAME_BYTES);

    // Start with silence so the first callback is not an underrun.
    let free = client.get_available_space_in_frames()? as usize;
    render.write_to_device(&vec![0u8; free * FRAME_BYTES], None)?;
    client.start_stream()?;
    let _ = ready.send(Ok(()));

    let mut playing = true;
    while playing && !stop.load(Ordering::Relaxed) {
        let _ = event.wait_for_event(200);
        // Fails when the device was removed, which ends the stream.
        let free = (client.get_available_space_in_frames()? as usize).min(frames.len());
        if free == 0 {
            continue;
        }
        let block = &mut frames[..free];
        block.fill([0.0; 2]);
        playing = fill(block);
        bytes.clear();
        for [l, r] in block {
            bytes.extend_from_slice(&l.to_le_bytes());
            bytes.extend_from_slice(&r.to_le_bytes());
        }
        render.write_to_device(&bytes, None)?;
    }
    if !playing {
        // Let the queued tail play out.
        while client.get_current_padding()? > 0 && !stop.load(Ordering::Relaxed) {
            let _ = event.wait_for_event(50);
        }
    }
    client.stop_stream()?;
    Ok(())
}

fn capture_loop(
    source: Source,
    sink: &mut dyn FnMut(&[Frame]),
    stop: &AtomicBool,
    ready: &mpsc::Sender<Result<(), String>>,
) -> Res<()> {
    let mut client = match source {
        Source::Device(id) => DeviceEnumerator::new()?.get_device(&id)?.get_iaudioclient()?,
        Source::Process(pid) => AudioClient::new_application_loopback_client(pid, true)?,
    };
    client.initialize_client(&format(), Direction::Capture, MODE, None)?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;
    client.start_stream()?;
    let _ = ready.send(Ok(()));

    let mut bytes: Vec<u8> = Vec::new();
    let mut frames: Vec<Frame> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        let _ = event.wait_for_event(200);
        loop {
            let packet = capture.get_next_packet_size()?.unwrap_or(0) as usize;
            if packet == 0 {
                break;
            }
            bytes.resize(packet * FRAME_BYTES, 0);
            let (count, _) = capture.read_from_device(&mut bytes)?;
            frames.clear();
            frames.extend(bytes[..count as usize * FRAME_BYTES].chunks_exact(FRAME_BYTES).map(|b| {
                [
                    f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                    f32::from_le_bytes([b[4], b[5], b[6], b[7]]),
                ]
            }));
            sink(&frames);
        }
    }
    client.stop_stream()?;
    Ok(())
}
