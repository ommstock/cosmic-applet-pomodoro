// SPDX-License-Identifier: GPL-3.0-or-later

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
    #[serde(default = "default_true")]
    pub white_noise_on_break: bool,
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

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_volume() -> u8 {
    20
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_duration_mins: 25,
            break_duration_mins: 5,
            long_break_duration_mins: 15,
            white_noise_on_break: true,
            volume_percent: 20,
            show_time_only: false,
        }
    }
}
