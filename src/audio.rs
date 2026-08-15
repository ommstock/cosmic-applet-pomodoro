// SPDX-License-Identifier: GPL-3.0-or-later

use std::f32::consts::PI;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct AudioPlayer {
    playing: Arc<AtomicBool>,
    child: Option<Child>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            playing: Arc::new(AtomicBool::new(false)),
            child: None,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    pub fn start(&mut self, volume_percent: u8) {
        if self.is_playing() {
            return;
        }

        self.playing.store(true, Ordering::SeqCst);
        let playing_flag = Arc::clone(&self.playing);

        let child_res = Command::new("aplay")
            .args(["-q", "-r", "44100", "-c", "2", "-f", "S16_LE", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();

        if let Ok(mut child) = child_res {
            let mut stdin = child.stdin.take();
            self.child = Some(child);

            thread::spawn(move || {
                let sample_rate = 44100.0f32;
                let vol = (volume_percent.max(5) as f32 / 100.0) * 0.28;

                // Frequencies for soothing Theta (6 Hz difference) & Alpha (10 Hz) Binaural Drone
                let freq_l1 = 174.0f32; // Solfeggio 174Hz (deep relaxation)
                let freq_r1 = 180.0f32; // 6Hz Theta beat for mental recovery

                let freq_l2 = 87.0f32;  // Warm Sub-harmonic
                let freq_r2 = 90.0f32;  // 3Hz Delta beat

                let freq_l3 = 261.6f32; // Middle C harmonic (ethereal layer)
                let freq_r3 = 267.6f32;

                let mut phase_l1 = 0.0f32;
                let mut phase_r1 = 0.0f32;
                let mut phase_l2 = 0.0f32;
                let mut phase_r2 = 0.0f32;
                let mut phase_l3 = 0.0f32;
                let mut phase_r3 = 0.0f32;
                let mut phase_lfo = 0.0f32;

                let mut last_noise = 0.0f32;
                let mut rng: u32 = 0x9e3779b9;
                let mut buffer = [0u8; 4096];

                while playing_flag.load(Ordering::Relaxed) {
                    if let Some(ref mut pipe) = stdin {
                        for chunk in buffer.chunks_exact_mut(4) {
                            // Phase increments
                            phase_l1 += (2.0 * PI * freq_l1) / sample_rate;
                            phase_r1 += (2.0 * PI * freq_r1) / sample_rate;
                            phase_l2 += (2.0 * PI * freq_l2) / sample_rate;
                            phase_r2 += (2.0 * PI * freq_r2) / sample_rate;
                            phase_l3 += (2.0 * PI * freq_l3) / sample_rate;
                            phase_r3 += (2.0 * PI * freq_r3) / sample_rate;
                            phase_lfo += (2.0 * PI * 0.12) / sample_rate; // 8.3s slow organic breathing cycle

                            if phase_l1 > 2.0 * PI { phase_l1 -= 2.0 * PI; }
                            if phase_r1 > 2.0 * PI { phase_r1 -= 2.0 * PI; }
                            if phase_l2 > 2.0 * PI { phase_l2 -= 2.0 * PI; }
                            if phase_r2 > 2.0 * PI { phase_r2 -= 2.0 * PI; }
                            if phase_l3 > 2.0 * PI { phase_l3 -= 2.0 * PI; }
                            if phase_r3 > 2.0 * PI { phase_r3 -= 2.0 * PI; }
                            if phase_lfo > 2.0 * PI { phase_lfo -= 2.0 * PI; }

                            // Slow atmospheric breathing swell
                            let swell = 0.80 + 0.20 * phase_lfo.sin();

                            // Micro soft-air background texture (3%)
                            rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5;
                            let noise_raw = ((rng as i32) as f32) / (i32::MAX as f32);
                            last_noise = (last_noise * 0.96) + (noise_raw * 0.04);

                            // Synthesize Left channel
                            let wave_l = (phase_l1.sin() * 0.45)
                                + (phase_l2.sin() * 0.35)
                                + (phase_l3.sin() * 0.15)
                                + (last_noise * 0.05);

                            // Synthesize Right channel (with binaural offset for brainwave entrainment)
                            let wave_r = (phase_r1.sin() * 0.45)
                                + (phase_r2.sin() * 0.35)
                                + (phase_r3.sin() * 0.15)
                                + (last_noise * 0.05);

                            let final_l = ((wave_l * swell * vol).clamp(-1.0, 1.0) * 32767.0) as i16;
                            let final_r = ((wave_r * swell * vol).clamp(-1.0, 1.0) * 32767.0) as i16;

                            let bytes_l = final_l.to_le_bytes();
                            let bytes_r = final_r.to_le_bytes();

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
