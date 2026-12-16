use crate::config::{MusicTrack, ThemeKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: usize = 2;
const BUFFER_FRAMES: usize = 2048;
const MAX_WAV_BYTES: u64 = 64 * 1024 * 1024;
const DELAY_L: usize = 19_845;
const DELAY_R: usize = 26_901;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientPreset {
    AetherDrift,
    WinterChimes,
    Hearthside,
    MidnightCalm,
}

impl AmbientPreset {
    #[must_use]
    pub const fn for_theme(theme: ThemeKind) -> Self {
        match theme {
            ThemeKind::Christmas | ThemeKind::FrostLight | ThemeKind::Nord => Self::WinterChimes,
            ThemeKind::PaperLight | ThemeKind::SoftPink | ThemeKind::SoftBrown => Self::Hearthside,
            ThemeKind::Halloween | ThemeKind::Crimson | ThemeKind::Obsidian => Self::MidnightCalm,
            ThemeKind::Aether
            | ThemeKind::Monochrome
            | ThemeKind::Gloss
            | ThemeKind::Aurora
            | ThemeKind::Emerald => Self::AetherDrift,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AetherDrift => "Aether Drift",
            Self::WinterChimes => "Winter Chimes",
            Self::Hearthside => "Hearthside",
            Self::MidnightCalm => "Midnight Calm",
        }
    }

    const fn step_samples(self) -> usize {
        match self {
            Self::AetherDrift => 20_045,
            Self::WinterChimes => 21_338,
            Self::Hearthside => 19_455,
            Self::MidnightCalm => 23_625,
        }
    }

    const fn chord_progression(self) -> [[f32; 4]; 4] {
        match self {
            Self::AetherDrift => [
                [174.61, 220.00, 261.63, 329.63],
                [130.81, 164.81, 196.00, 246.94],
                [196.00, 246.94, 293.66, 329.63],
                [220.00, 261.63, 329.63, 392.00],
            ],
            Self::WinterChimes => [
                [130.81, 196.00, 246.94, 293.66],
                [123.47, 196.00, 246.94, 293.66],
                [220.00, 261.63, 329.63, 392.00],
                [174.61, 220.00, 261.63, 329.63],
            ],
            Self::Hearthside => [
                [146.83, 220.00, 277.18, 329.63],
                [110.00, 164.81, 220.00, 277.18],
                [123.47, 185.00, 220.00, 293.66],
                [196.00, 246.94, 293.66, 369.99],
            ],
            Self::MidnightCalm => [
                [146.83, 174.61, 220.00, 261.63],
                [116.54, 174.61, 220.00, 293.66],
                [196.00, 233.08, 293.66, 349.23],
                [220.00, 261.63, 329.63, 392.00],
            ],
        }
    }

    const fn melody_scale(self) -> [f32; 8] {
        match self {
            Self::AetherDrift => [
                523.25, 587.33, 659.25, 783.99, 880.00, 1046.50, 659.25, 440.00,
            ],
            Self::WinterChimes => [
                523.25, 587.33, 659.25, 783.99, 987.77, 1046.50, 1174.66, 783.99,
            ],
            Self::Hearthside => [
                587.33, 659.25, 739.99, 880.00, 987.77, 1174.66, 739.99, 440.00,
            ],
            Self::MidnightCalm => [
                440.00, 523.25, 587.33, 659.25, 698.46, 880.00, 523.25, 349.23,
            ],
        }
    }
}

#[derive(Clone, Copy)]
struct BellVoice {
    active: bool,
    freq: f32,
    phase: f32,
    age: f32,
    decay: f32,
    amp: f32,
    pan: f32,
    brightness: f32,
}

impl Default for BellVoice {
    fn default() -> Self {
        Self {
            active: false,
            freq: 440.0,
            phase: 0.0,
            age: 0.0,
            decay: 1.5,
            amp: 0.0,
            pan: 0.0,
            brightness: 0.16,
        }
    }
}

struct AmbientSynth {
    preset: AmbientPreset,
    pad_phases: [f32; 4],
    pad_freqs: [f32; 4],
    lfo_phase: f32,
    voices: [BellVoice; 8],
    next_voice: usize,
    step_counter: usize,
    step_index: usize,
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    delay_idx_l: usize,
    delay_idx_r: usize,
    damp_l: f32,
    damp_r: f32,
    lp_l: f32,
    lp_r: f32,
}

impl AmbientSynth {
    fn new(preset: AmbientPreset) -> Self {
        let initial_chord = preset.chord_progression()[0];
        Self {
            preset,
            pad_phases: [0.0; 4],
            pad_freqs: initial_chord,
            lfo_phase: 0.0,
            voices: [BellVoice::default(); 8],
            next_voice: 0,
            step_counter: preset.step_samples(),
            step_index: 0,
            delay_l: vec![0.0; DELAY_L],
            delay_r: vec![0.0; DELAY_R],
            delay_idx_l: 0,
            delay_idx_r: 0,
            damp_l: 0.0,
            damp_r: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    fn set_preset(&mut self, preset: AmbientPreset) {
        if self.preset != preset {
            self.preset = preset;
        }
    }

    fn trigger_note(&mut self, freq: f32, amp: f32, decay: f32, pan: f32, brightness: f32) {
        let idx = self.next_voice;
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        self.voices[idx] = BellVoice {
            active: true,
            freq,
            phase: 0.0,
            age: 0.0,
            decay,
            amp,
            pan: pan.clamp(-0.6, 0.6),
            brightness,
        };
    }

    fn advance_step(&mut self) {
        let bar = (self.step_index / 8) % 4;
        let beat = self.step_index % 8;
        let chord = self.preset.chord_progression()[bar];
        let scale = self.preset.melody_scale();
        let phrase = (self.step_index / 32) % 4;
        let pattern: [Option<usize>; 8] = match phrase {
            0 => [Some(0), None, Some(2), None, Some(4), None, Some(3), None],
            1 => [
                Some(1),
                None,
                Some(3),
                Some(4),
                None,
                Some(5),
                None,
                Some(2),
            ],
            2 => [Some(0), None, Some(4), None, Some(6), None, Some(5), None],
            _ => [Some(2), None, Some(0), None, Some(3), None, Some(7), None],
        };
        if beat == 0 {
            self.trigger_note(chord[0] * 0.5, 0.14, 0.65, -0.1, 0.06);
        }
        if beat == 4 && phrase % 2 == 1 {
            self.trigger_note(chord[2], 0.11, 0.85, 0.18, 0.12);
        }
        if let Some(degree) = pattern[beat] {
            let freq = scale[(degree + bar) % scale.len()];
            let bright = match self.preset {
                AmbientPreset::WinterChimes => 0.28,
                AmbientPreset::MidnightCalm => 0.09,
                AmbientPreset::Hearthside => 0.15,
                AmbientPreset::AetherDrift => 0.18,
            };
            let pan = ((beat as f32) / 7.0 - 0.5) * 0.5;
            self.trigger_note(freq, 0.16, 0.95, pan, bright);
        }
        self.step_index = self.step_index.wrapping_add(1);
    }

    fn next_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / SAMPLE_RATE as f32;
        if self.step_counter >= self.preset.step_samples() {
            self.step_counter = 0;
            self.advance_step();
        }
        self.step_counter += 1;

        let bar = (self.step_index.saturating_sub(1) / 8) % 4;
        let target_chord = self.preset.chord_progression()[bar];
        for i in 0..4 {
            self.pad_freqs[i] += (target_chord[i] - self.pad_freqs[i]) * 0.00025;
            self.pad_phases[i] = (self.pad_phases[i] + self.pad_freqs[i] * dt) % 1.0;
        }
        self.lfo_phase = (self.lfo_phase + 0.11 * dt) % 1.0;
        let lfo = 0.72 + 0.28 * (self.lfo_phase * std::f32::consts::TAU).sin();

        let mut pad_l = 0.0_f32;
        let mut pad_r = 0.0_f32;
        for (i, &phase) in self.pad_phases.iter().enumerate() {
            let ang = phase * std::f32::consts::TAU;
            let tone = ang.sin() * 0.85 + (ang * 2.0).sin() * 0.12;
            let pan = (i as f32 - 1.5) * 0.18;
            pad_l += tone * (1.0 - pan) * 0.055;
            pad_r += tone * (1.0 + pan) * 0.055;
        }
        pad_l *= lfo;
        pad_r *= lfo;

        let mut bell_l = 0.0_f32;
        let mut bell_r = 0.0_f32;
        for voice in &mut self.voices {
            if !voice.active {
                continue;
            }
            voice.age += dt;
            if voice.age > 6.5 {
                voice.active = false;
                continue;
            }
            voice.phase = (voice.phase + voice.freq * dt) % 1.0;
            let attack = (voice.age / 0.024).min(1.0);
            let smooth_att = attack * attack * (3.0 - 2.0 * attack);
            let env = smooth_att * (-voice.age * voice.decay).exp() * voice.amp;
            if env < 0.0002 && voice.age > 0.1 {
                voice.active = false;
                continue;
            }
            let ang = voice.phase * std::f32::consts::TAU;
            let partial2 = (ang * 2.0).sin() * voice.brightness * (-voice.age * 2.4).exp();
            let partial3 = (ang * 3.0).sin() * (voice.brightness * 0.35) * (-voice.age * 4.5).exp();
            let sample = (ang.sin() + partial2 + partial3) * env;
            let left_g = 0.5 * (1.0 - voice.pan);
            let right_g = 0.5 * (1.0 + voice.pan);
            bell_l += sample * left_g;
            bell_r += sample * right_g;
        }

        let dry_l = pad_l + bell_l;
        let dry_r = pad_r + bell_r;

        let tap_l = self.delay_l[self.delay_idx_l];
        let tap_r = self.delay_r[self.delay_idx_r];
        self.damp_l += 0.22 * (tap_r - self.damp_l);
        self.damp_r += 0.22 * (tap_l - self.damp_r);
        self.delay_l[self.delay_idx_l] = dry_l + self.damp_l * 0.36;
        self.delay_r[self.delay_idx_r] = dry_r + self.damp_r * 0.36;
        self.delay_idx_l = (self.delay_idx_l + 1) % self.delay_l.len();
        self.delay_idx_r = (self.delay_idx_r + 1) % self.delay_r.len();

        let mix_l = dry_l + tap_l * 0.34;
        let mix_r = dry_r + tap_r * 0.34;
        self.lp_l += 0.38 * (mix_l - self.lp_l);
        self.lp_r += 0.38 * (mix_r - self.lp_r);
        ((self.lp_l * 1.15).tanh(), (self.lp_r * 1.15).tanh())
    }
}

struct CustomBuffer {
    name: String,
    samples: Arc<Vec<f32>>,
    cursor: usize,
}

struct SharedAudio {
    synth: AmbientSynth,
    custom: Option<CustomBuffer>,
    current_gain: f32,
    target_gain: f32,
}

impl SharedAudio {
    fn fill(&mut self, output: &mut [f32]) {
        let ramp_step = 1.0 / (SAMPLE_RATE as f32 * 0.18);
        for frame in output.chunks_mut(CHANNELS) {
            if (self.current_gain - self.target_gain).abs() <= ramp_step {
                self.current_gain = self.target_gain;
            } else if self.current_gain < self.target_gain {
                self.current_gain += ramp_step;
            } else {
                self.current_gain -= ramp_step;
            }

            let (l, r) = if let Some(custom) = &mut self.custom {
                if custom.samples.len() >= 2 {
                    let idx = (custom.cursor * CHANNELS) % custom.samples.len();
                    let l = custom.samples[idx];
                    let r = custom.samples[(idx + 1).min(custom.samples.len() - 1)];
                    let frames = custom.samples.len() / CHANNELS;
                    custom.cursor = (custom.cursor + 1) % frames.max(1);
                    (l, r)
                } else {
                    self.synth.next_frame()
                }
            } else {
                self.synth.next_frame()
            };

            let gain = self.current_gain;
            frame[0] = (l * gain).clamp(-0.98, 0.98);
            if frame.len() > 1 {
                frame[1] = (r * gain).clamp(-0.98, 0.98);
            }
        }
    }
}

pub struct MusicEngine {
    shared: Arc<Mutex<SharedAudio>>,
    device: Option<tinyaudio::OutputDevice>,
    last_open_failure: Option<Instant>,
    silent_since: Option<Instant>,
    loaded_custom_path: Option<PathBuf>,
}

impl Default for MusicEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl MusicEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Mutex::new(SharedAudio {
                synth: AmbientSynth::new(AmbientPreset::AetherDrift),
                custom: None,
                current_gain: 0.0,
                target_gain: 0.0,
            })),
            device: None,
            last_open_failure: None,
            silent_since: None,
            loaded_custom_path: None,
        }
    }

    pub fn update(
        &mut self,
        should_play: bool,
        volume: f32,
        track: &MusicTrack,
        theme: ThemeKind,
        music_dir: &Path,
    ) {
        let preset = match track {
            MusicTrack::MatchTheme => AmbientPreset::for_theme(theme),
            MusicTrack::AetherDrift => AmbientPreset::AetherDrift,
            MusicTrack::WinterChimes => AmbientPreset::WinterChimes,
            MusicTrack::Hearthside => AmbientPreset::Hearthside,
            MusicTrack::MidnightCalm => AmbientPreset::MidnightCalm,
            MusicTrack::Custom(_) => AmbientPreset::for_theme(theme),
        };

        let custom_path = match track {
            MusicTrack::Custom(name) => crate::utils::fs::safe_file_name(name)
                .ok()
                .map(|safe| music_dir.join(safe))
                .filter(|p| p.is_file()),
            _ => None,
        };

        if custom_path != self.loaded_custom_path {
            self.loaded_custom_path = custom_path.clone();
            let loaded = custom_path
                .as_deref()
                .and_then(|p| load_wav_file(p).ok())
                .map(|(name, samples)| CustomBuffer {
                    name,
                    samples: Arc::new(samples),
                    cursor: 0,
                });
            if let Ok(mut guard) = self.shared.lock() {
                guard.custom = loaded;
            }
        }

        let target_gain = if should_play {
            volume.clamp(0.0, 1.0) * 0.45
        } else {
            0.0
        };

        let current_gain = if let Ok(mut guard) = self.shared.lock() {
            guard.synth.set_preset(preset);
            guard.target_gain = target_gain;
            guard.current_gain
        } else {
            0.0
        };

        if should_play && target_gain > 0.0005 {
            self.silent_since = None;
            if self.device.is_none() {
                let retry_blocked = self
                    .last_open_failure
                    .is_some_and(|at| at.elapsed() < Duration::from_secs(30));
                if !retry_blocked {
                    self.open_device();
                }
            }
        } else if self.device.is_some() && current_gain <= 0.0005 {
            let now = Instant::now();
            let since = *self.silent_since.get_or_insert(now);
            if now.duration_since(since) >= Duration::from_millis(250) {
                self.stop();
            }
        }
    }

    fn open_device(&mut self) {
        let shared = Arc::clone(&self.shared);
        let params = tinyaudio::OutputDeviceParameters {
            channels_count: CHANNELS,
            sample_rate: SAMPLE_RATE as usize,
            channel_sample_count: BUFFER_FRAMES,
        };
        match tinyaudio::run_output_device(params, move |data| {
            if let Ok(mut guard) = shared.try_lock() {
                guard.fill(data);
            } else {
                data.fill(0.0);
            }
        }) {
            Ok(device) => {
                self.device = Some(device);
                self.last_open_failure = None;
            }
            Err(error) => {
                tracing::debug!("Audio output device unavailable: {error}");
                self.last_open_failure = Some(Instant::now());
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut device) = self.device.take() {
            device.close();
        }
        self.silent_since = None;
        if let Ok(mut guard) = self.shared.lock() {
            guard.current_gain = 0.0;
            guard.target_gain = 0.0;
        }
    }

    #[must_use]
    pub fn active_custom_name(&self) -> Option<String> {
        self.shared
            .lock()
            .ok()
            .and_then(|guard| guard.custom.as_ref().map(|c| c.name.clone()))
    }
}

#[must_use]
pub fn list_custom_tracks(music_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(music_dir) else {
        return Vec::new();
    };
    let mut files: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let ext = path.extension()?.to_str()?;
            if !ext.eq_ignore_ascii_case("wav") {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            crate::utils::fs::safe_file_name(&name).ok()?;
            Some(name)
        })
        .collect();
    files.sort_by_key(|a| a.to_ascii_lowercase());
    files
}

fn load_wav_file(path: &Path) -> Result<(String, Vec<f32>), String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_WAV_BYTES {
        return Err("Custom music file exceeds 64 MB limit.".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let samples = parse_wav_stereo_f32(&bytes)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Custom track")
        .to_string();
    Ok((name, samples))
}

pub fn parse_wav_stereo_f32(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Invalid WAV header.".to_string());
    }
    let mut offset = 12usize;
    let mut format_tag = 0u16;
    let mut channels = 0u16;
    let mut src_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while offset + 8 <= bytes.len() {
        let chunk_id = &bytes[offset..offset + 4];
        let chunk_len = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let payload_start = offset + 8;
        let payload_end = payload_start.saturating_add(chunk_len);
        if payload_end > bytes.len() {
            break;
        }
        let payload = &bytes[payload_start..payload_end];
        if chunk_id == b"fmt " && payload.len() >= 16 {
            format_tag = u16::from_le_bytes([payload[0], payload[1]]);
            channels = u16::from_le_bytes([payload[2], payload[3]]);
            src_rate = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);
        } else if chunk_id == b"data" {
            data_slice = Some(payload);
            break;
        }
        offset = payload_end + (chunk_len % 2);
    }

    let raw = data_slice.ok_or_else(|| "WAV file has no audio data chunk.".to_string())?;
    if channels == 0 || channels > 2 || src_rate == 0 {
        return Err("Unsupported WAV channel count or sample rate.".to_string());
    }
    let bytes_per_sample = match (format_tag, bits_per_sample) {
        (1, 8) => 1usize,
        (1, 16) => 2usize,
        (1, 24) => 3usize,
        (1, 32) | (3, 32) => 4usize,
        _ => return Err("Unsupported WAV encoding.".to_string()),
    };
    let frame_bytes = bytes_per_sample * channels as usize;
    let frame_count = raw.len() / frame_bytes;
    if frame_count == 0 {
        return Err("WAV file contains zero audio frames.".to_string());
    }

    let decode_sample = |slice: &[u8]| -> f32 {
        match (format_tag, bits_per_sample) {
            (1, 8) => (slice[0] as f32 - 128.0) / 128.0,
            (1, 16) => i16::from_le_bytes([slice[0], slice[1]]) as f32 / 32768.0,
            (1, 24) => {
                let sign = if slice[2] & 0x80 != 0 { 0xff } else { 0x00 };
                i32::from_le_bytes([slice[0], slice[1], slice[2], sign]) as f32 / 8_388_608.0
            }
            (1, 32) => {
                i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]) as f32
                    / 2_147_483_648.0
            }
            (3, 32) => {
                f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]).clamp(-1.0, 1.0)
            }
            _ => 0.0,
        }
    };

    let mut stereo = Vec::with_capacity(frame_count * 2);
    for i in 0..frame_count {
        let base = i * frame_bytes;
        let left = decode_sample(&raw[base..base + bytes_per_sample]);
        let right = if channels == 2 {
            decode_sample(&raw[base + bytes_per_sample..base + 2 * bytes_per_sample])
        } else {
            left
        };
        stereo.push(left);
        stereo.push(right);
    }

    if src_rate == SAMPLE_RATE {
        return Ok(stereo);
    }

    let out_frames = ((frame_count as f64) * (SAMPLE_RATE as f64) / (src_rate as f64))
        .round()
        .max(1.0) as usize;
    let mut resampled = Vec::with_capacity(out_frames * 2);
    let ratio = src_rate as f64 / SAMPLE_RATE as f64;
    for i in 0..out_frames {
        let pos = i as f64 * ratio;
        let idx0 = (pos.floor() as usize).min(frame_count - 1);
        let idx1 = (idx0 + 1).min(frame_count - 1);
        let frac = (pos - idx0 as f64) as f32;
        let l0 = stereo[idx0 * 2];
        let r0 = stereo[idx0 * 2 + 1];
        let l1 = stereo[idx1 * 2];
        let r1 = stereo[idx1 * 2 + 1];
        resampled.push(l0 + (l1 - l0) * frac);
        resampled.push(r0 + (r1 - r0) * frac);
    }
    Ok(resampled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambient_synth_generates_bounded_non_silent_stereo_audio() {
        for preset in [
            AmbientPreset::AetherDrift,
            AmbientPreset::WinterChimes,
            AmbientPreset::Hearthside,
            AmbientPreset::MidnightCalm,
        ] {
            let mut synth = AmbientSynth::new(preset);
            let mut max_abs = 0.0_f32;
            for _ in 0..(SAMPLE_RATE as usize) {
                let (l, r) = synth.next_frame();
                assert!(l.is_finite() && r.is_finite());
                assert!(l.abs() <= 1.0 && r.abs() <= 1.0);
                max_abs = max_abs.max(l.abs()).max(r.abs());
            }
            assert!(max_abs > 0.01, "{preset:?} stayed near silent: {max_abs}");
        }
    }

    #[test]
    fn theme_mapping_matches_seasonal_and_dark_themes() {
        assert_eq!(
            AmbientPreset::for_theme(ThemeKind::Christmas),
            AmbientPreset::WinterChimes
        );
        assert_eq!(
            AmbientPreset::for_theme(ThemeKind::Aether),
            AmbientPreset::AetherDrift
        );
        assert_eq!(
            AmbientPreset::for_theme(ThemeKind::PaperLight),
            AmbientPreset::Hearthside
        );
        assert_eq!(
            AmbientPreset::for_theme(ThemeKind::Halloween),
            AmbientPreset::MidnightCalm
        );
    }

    #[test]
    fn wav_parser_decodes_16bit_mono_pcm() {
        let samples = [0i16, 16384, -16384, 0];
        let data_bytes = (samples.len() * 2) as u32;
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
        wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_bytes.to_le_bytes());
        for s in samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        let decoded = parse_wav_stereo_f32(&wav).unwrap();
        assert_eq!(decoded.len(), samples.len() * 2);
        assert!((decoded[2] - 0.5).abs() < 0.001);
        assert_eq!(decoded[2], decoded[3]);
    }
}
