// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SoundProfile {
    #[default]
    None,
    BinauralTheta,
    BinauralAlpha,
    SoftRain,
    BrownNoise,
    WhiteNoise,
}

impl SoundProfile {
    pub const ALL_NAMES: [&'static str; 6] = [
        "Ninguno (Silencio)",
        "🌌 Binaural Theta (6Hz Relax)",
        "⚡ Binaural Alpha (10Hz Focus)",
        "🌧️ Lluvia Suave / Soft Rain",
        "🌊 Ruido Marrón / Cascada",
        "💨 Ruido Blanco / White Noise",
    ];

    pub fn to_index(self) -> usize {
        match self {
            SoundProfile::None => 0,
            SoundProfile::BinauralTheta => 1,
            SoundProfile::BinauralAlpha => 2,
            SoundProfile::SoftRain => 3,
            SoundProfile::BrownNoise => 4,
            SoundProfile::WhiteNoise => 5,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => SoundProfile::BinauralTheta,
            2 => SoundProfile::BinauralAlpha,
            3 => SoundProfile::SoftRain,
            4 => SoundProfile::BrownNoise,
            5 => SoundProfile::WhiteNoise,
            _ => SoundProfile::None,
        }
    }
}

pub struct AudioPlayer {
    playing: Arc<AtomicBool>,
    child: Option<Child>,
    current_profile: SoundProfile,
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            playing: Arc::new(AtomicBool::new(false)),
            child: None,
            current_profile: SoundProfile::None,
        }
    }



    pub fn start(&mut self, profile: SoundProfile, volume_percent: u8) {
        self.stop();

        if profile == SoundProfile::None {
            return;
        }

        self.current_profile = profile;
        self.playing.store(true, Ordering::SeqCst);
        let playing_flag = Arc::clone(&self.playing);

        // Native PipeWire pw-cat (priority), then paplay, then aplay
        let child_res = Command::new("pw-cat")
            .args(["-p", "--raw", "--format=s16", "--rate=44100", "--channels=2", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| {
                Command::new("paplay")
                    .args(["--raw", "--rate=44100", "--channels=2", "--format=s16le"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            })
            .or_else(|_| {
                Command::new("aplay")
                    .args(["-D", "default", "-q", "-r", "44100", "-c", "2", "-f", "S16_LE", "-"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            });

        if let Ok(mut child) = child_res {
            let mut stdin = child.stdin.take();
            self.child = Some(child);

            thread::spawn(move || {
                let sample_rate = 44100.0f32;
                let vol = (volume_percent.max(10) as f32 / 100.0) * 0.55;

                let mut phase_l1 = 0.0f32;
                let mut phase_r1 = 0.0f32;
                let mut phase_l2 = 0.0f32;
                let mut phase_r2 = 0.0f32;
                let mut phase_lfo = 0.0f32;

                let mut last_l = 0.0f32;
                let mut last_r = 0.0f32;
                let mut rng: u32 = 0x853c49e7;
                let mut buffer = [0u8; 4096];

                while playing_flag.load(Ordering::Relaxed) {
                    if let Some(ref mut pipe) = stdin {
                        for chunk in buffer.chunks_exact_mut(4) {
                            let (sample_l_f32, sample_r_f32) = match profile {
                                SoundProfile::BinauralTheta => {
                                    // 6 Hz beat: Left 318 Hz, Right 324 Hz + sub 159 Hz / 162 Hz
                                    phase_l1 += (2.0 * PI * 318.0) / sample_rate;
                                    phase_r1 += (2.0 * PI * 324.0) / sample_rate;
                                    phase_l2 += (2.0 * PI * 159.0) / sample_rate;
                                    phase_r2 += (2.0 * PI * 162.0) / sample_rate;
                                    phase_lfo += (2.0 * PI * 0.15) / sample_rate;

                                    if phase_l1 > 2.0 * PI { phase_l1 -= 2.0 * PI; }
                                    if phase_r1 > 2.0 * PI { phase_r1 -= 2.0 * PI; }
                                    if phase_l2 > 2.0 * PI { phase_l2 -= 2.0 * PI; }
                                    if phase_r2 > 2.0 * PI { phase_r2 -= 2.0 * PI; }
                                    if phase_lfo > 2.0 * PI { phase_lfo -= 2.0 * PI; }

                                    let swell = 0.85 + 0.15 * phase_lfo.sin();

                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let noise = (((rng as i32) as f32) / (i32::MAX as f32)) * 0.04;

                                    let l = (phase_l1.sin() * 0.55 + phase_l2.sin() * 0.40 + noise) * swell;
                                    let r = (phase_r1.sin() * 0.55 + phase_r2.sin() * 0.40 + noise) * swell;
                                    (l, r)
                                }
                                SoundProfile::BinauralAlpha => {
                                    // 10 Hz beat: Left 432 Hz, Right 442 Hz (Focus)
                                    phase_l1 += (2.0 * PI * 432.0) / sample_rate;
                                    phase_r1 += (2.0 * PI * 442.0) / sample_rate;
                                    phase_l2 += (2.0 * PI * 216.0) / sample_rate;
                                    phase_r2 += (2.0 * PI * 221.0) / sample_rate;

                                    if phase_l1 > 2.0 * PI { phase_l1 -= 2.0 * PI; }
                                    if phase_r1 > 2.0 * PI { phase_r1 -= 2.0 * PI; }
                                    if phase_l2 > 2.0 * PI { phase_l2 -= 2.0 * PI; }
                                    if phase_r2 > 2.0 * PI { phase_r2 -= 2.0 * PI; }

                                    let l = phase_l1.sin() * 0.60 + phase_l2.sin() * 0.35;
                                    let r = phase_r1.sin() * 0.60 + phase_r2.sin() * 0.35;
                                    (l, r)
                                }
                                SoundProfile::SoftRain => {
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_l = ((rng as i32) as f32) / (i32::MAX as f32);
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_r = ((rng as i32) as f32) / (i32::MAX as f32);

                                    last_l = (last_l * 0.88) + (raw_l * 0.12);
                                    last_r = (last_r * 0.88) + (raw_r * 0.12);
                                    (last_l * 0.9, last_r * 0.9)
                                }
                                SoundProfile::BrownNoise => {
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_l = ((rng as i32) as f32) / (i32::MAX as f32);
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_r = ((rng as i32) as f32) / (i32::MAX as f32);

                                    last_l = (last_l * 0.95) + (raw_l * 0.05);
                                    last_r = (last_r * 0.95) + (raw_r * 0.05);
                                    (last_l * 1.5, last_r * 1.5)
                                }
                                SoundProfile::WhiteNoise => {
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_l = ((rng as i32) as f32) / (i32::MAX as f32);
                                    rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                                    let raw_r = ((rng as i32) as f32) / (i32::MAX as f32);
                                    (raw_l * 0.35, raw_r * 0.35)
                                }
                                SoundProfile::None => (0.0, 0.0),
                            };

                            let sample_l = ((sample_l_f32 * vol).clamp(-1.0, 1.0) * 32767.0) as i16;
                            let sample_r = ((sample_r_f32 * vol).clamp(-1.0, 1.0) * 32767.0) as i16;

                            let bytes_l = sample_l.to_le_bytes();
                            let bytes_r = sample_r.to_le_bytes();

                            chunk[0] = bytes_l[0];
                            chunk[1] = bytes_l[1];
                            chunk[2] = bytes_r[0];
                            chunk[3] = bytes_r[1];
                        }

                        if pipe.write_all(&buffer).is_err() {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            });
        }
    }

    pub fn stop(&mut self) {
        self.playing.store(false, Ordering::SeqCst);
        self.current_profile = SoundProfile::None;
        if let Some(mut child) = self.child.take() {
            _ = child.kill();
            _ = child.wait();
        }
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}
