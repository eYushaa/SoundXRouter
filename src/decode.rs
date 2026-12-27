//! Decodes mp3/wav/flac/ogg files into 48 kHz stereo frames.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

pub const SAMPLE_RATE: u32 = 48_000;
pub type Frame = [f32; 2];

pub fn load(path: &Path) -> Result<Arc<Vec<Frame>>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            MediaSourceStream::new(Box::new(file), Default::default()),
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| e.to_string())?;
    let track = format.default_track(TrackType::Audio).ok_or("no audio track")?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or("unknown audio codec")?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|e| e.to_string())?;

    let mut frames: Vec<Frame> = Vec::new();
    let mut rate = SAMPLE_RATE;
    let mut samples: Vec<f32> = Vec::new();
    // Like any player, keep what was decoded when a damaged file ends with an error.
    while let Ok(Some(packet)) = format.next_packet() {
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                rate = buf.spec().rate();
                let channels = buf.spec().channels().count().max(1);
                buf.copy_to_vec_interleaved(&mut samples);
                frames.extend(samples.chunks_exact(channels).map(|c| match c {
                    [mono] => [*mono, *mono],
                    _ => [c[0], c[1]],
                }));
            }
            Err(Error::IoError(_) | Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    if frames.is_empty() {
        return Err("no audio could be decoded".into());
    }
    Ok(Arc::new(resample(frames, rate, SAMPLE_RATE)))
}

/// Linear interpolation.
fn resample(data: Vec<Frame>, from: u32, to: u32) -> Vec<Frame> {
    if from == to || data.len() < 2 {
        return data;
    }
    let len = (data.len() as u64 * to as u64 / from as u64).max(1) as usize;
    let step = from as f64 / to as f64;
    let last = data.len() - 1;
    (0..len)
        .map(|i| {
            let pos = i as f64 * step;
            let idx = (pos as usize).min(last);
            let frac = (pos - idx as f64) as f32;
            let (a, b) = (data[idx], data[(idx + 1).min(last)]);
            [a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_keeps_duration_and_shape() {
        let ramp: Vec<Frame> = (0..44_100).map(|i| [i as f32, -(i as f32)]).collect();
        let out = resample(ramp, 44_100, 48_000);
        assert_eq!(out.len(), 48_000);
        assert!((out[24_000][0] - 22_050.0).abs() < 1.0);
        assert_eq!(out[24_000][0], -out[24_000][1]);
    }

    #[test]
    fn decodes_mono_wav_to_stereo() {
        let path = std::env::temp_dir().join(format!("soundx_decode_{}.wav", std::process::id()));
        let samples: Vec<i16> = vec![16_384; 480];
        let bytes = samples.len() as u32 * 2;
        let mut wav = Vec::new();
        wav.extend(b"RIFF");
        wav.extend((36 + bytes).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend([1u8, 0, 1, 0]);
        wav.extend(48_000u32.to_le_bytes());
        wav.extend(96_000u32.to_le_bytes());
        wav.extend([2u8, 0, 16, 0]);
        wav.extend(b"data");
        wav.extend(bytes.to_le_bytes());
        samples.iter().for_each(|s| wav.extend(s.to_le_bytes()));
        std::fs::write(&path, wav).unwrap();
        let decoded = load(&path);
        std::fs::remove_file(&path).unwrap();
        let decoded = decoded.unwrap();
        assert_eq!(decoded.len(), 480);
        assert!((decoded[100][0] - 0.5).abs() < 0.001 && decoded[100][0] == decoded[100][1]);
    }
}
