// SPDX-License-Identifier: GPL-3.0-or-later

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

        // Try pw-play, then paplay, then aplay
        let child_res = Command::new("pw-play")
            .args(["--rate", "44100", "--channels", "2", "--format", "s16", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| {
                Command::new("paplay")
                    .args(["--raw", "--rate=44100", "--channels=2", "--format=s16le", "-"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            })
            .or_else(|_| {
                Command::new("aplay")
                    .args(["-r", "44100", "-c", "2", "-f", "S16_LE", "-"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            });

        if let Ok(mut child) = child_res {
            let mut stdin = child.stdin.take();
            self.child = Some(child);

            thread::spawn(move || {
                let mut last_l = 0.0f32;
                let mut last_r = 0.0f32;
                let vol = (volume_percent as f32 / 100.0) * 0.15; // Soft gentle scale

                let mut rng_state: u32 = 0x12345678;
                let mut buffer = [0u8; 4096];

                while playing_flag.load(Ordering::Relaxed) {
                    if let Some(ref mut pipe) = stdin {
                        for chunk in buffer.chunks_exact_mut(4) {
                            // Fast Xorshift PRNG for uniform white noise
                            rng_state ^= rng_state << 13;
                            rng_state ^= rng_state >> 17;
                            rng_state ^= rng_state << 5;
                            let raw_l = ((rng_state as i32) as f32) / (i32::MAX as f32);

                            rng_state ^= rng_state << 13;
                            rng_state ^= rng_state >> 17;
                            rng_state ^= rng_state << 5;
                            let raw_r = ((rng_state as i32) as f32) / (i32::MAX as f32);

                            // Brownian / Pink low-pass smoothing (smooth waterfall / ocean breeze)
                            last_l = (last_l * 0.94) + (raw_l * 0.06);
                            last_r = (last_r * 0.94) + (raw_r * 0.06);

                            let sample_l = ((last_l * vol).clamp(-1.0, 1.0) * 32767.0) as i16;
                            let sample_r = ((last_r * vol).clamp(-1.0, 1.0) * 32767.0) as i16;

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
