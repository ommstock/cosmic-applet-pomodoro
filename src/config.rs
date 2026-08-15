// SPDX-License-Identifier: GPL-3.0-or-later

use crate::audio::SoundProfile;
use cosmic::cosmic_config::{self, cosmic_config_derive::CosmicConfigEntry, CosmicConfigEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, CosmicConfigEntry, Serialize, Deserialize, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    #[serde(default = "default_work_duration")]
    pub work_duration_mins: u32,
    #[serde(default = "default_break_duration")]
    pub break_duration_mins: u32,
    #[serde(default = "default_long_break_duration")]
    pub long_break_duration_mins: u32,
    #[serde(default = "default_work_sound")]
    pub work_sound: SoundProfile,
    #[serde(default = "default_break_sound")]
    pub break_sound: SoundProfile,
    #[serde(default = "default_volume")]
    pub volume_percent: u8,
    #[serde(default = "default_false")]
    pub show_time_only: bool,
}

fn default_work_duration() -> u32 {
    25
}

fn default_break_duration() -> u32 {
    5
}

fn default_long_break_duration() -> u32 {
    15
}

fn default_work_sound() -> SoundProfile {
    SoundProfile::None
}

fn default_break_sound() -> SoundProfile {
    SoundProfile::BinauralTheta
}

fn default_false() -> bool {
    false
}

fn default_volume() -> u8 {
    40
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_duration_mins: 25,
            break_duration_mins: 5,
            long_break_duration_mins: 15,
            work_sound: SoundProfile::None,
            break_sound: SoundProfile::BinauralTheta,
            volume_percent: 40,
            show_time_only: false,
        }
    }
}
