// SPDX-License-Identifier: GPL-3.0-or-later

use crate::audio::{AudioPlayer, SoundProfile};
use crate::config::Config;
use crate::fl;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{futures, window::Id, Alignment, Length, Limits, Subscription};
use cosmic::prelude::*;
use cosmic::theme;
use cosmic::widget;
use futures::SinkExt;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Work,
    Break,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerStatus {
    Stopped,
    Running,
    Paused,
}

pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    config_handler: Option<cosmic_config::Config>,
    mode: Mode,
    status: TimerStatus,
    time_left_secs: u32,
    completed_pomodoros: u32,
    audio: AudioPlayer,
    test_sound_playing: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    Tick,
    StartTimer,
    PauseTimer,
    ResumeTimer,
    ResetTimer,
    SkipPhase,
    SelectWorkSound(usize),
    SelectBreakSound(usize),
    ToggleTestSound,
    ToggleShowTimeOnly(bool),
    UpdateConfig(Config),
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.system76.CosmicAppletPomodoro";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let config_handler = cosmic_config::Config::new(Self::APP_ID, Config::VERSION).ok();
        let config = config_handler
            .as_ref()
            .and_then(|handler| Config::get_entry(handler).ok())
            .unwrap_or_default();

        let initial_time = config.work_duration_mins * 60;

        let app = AppModel {
            core,
            popup: None,
            config,
            config_handler,
            mode: Mode::Work,
            status: TimerStatus::Stopped,
            time_left_secs: initial_time,
            completed_pomodoros: 0,
            audio: AudioPlayer::new(),
            test_sound_playing: false,
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let svg_data = generate_panel_svg(
            self.config.show_time_only,
            self.mode,
            self.status,
            self.time_left_secs,
        );

        let icon_handle = widget::icon::from_svg_bytes(svg_data.into_bytes()).symbolic(false);

        self.core
            .applet
            .icon_button_from_handle(icon_handle)
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let mins = self.time_left_secs / 60;
        let secs = self.time_left_secs % 60;
        let time_display = format!("{:02}:{:02}", mins, secs);

        // Header: Mode title badge
        let mode_text = match self.mode {
            Mode::Work => fl!("mode-work"),
            Mode::Break => fl!("mode-break"),
            Mode::LongBreak => fl!("mode-long-break"),
        };

        let mode_badge = widget::container(widget::text(mode_text).size(13))
            .padding([3, 12])
            .class(match self.mode {
                Mode::Work => theme::Container::Primary,
                Mode::Break | Mode::LongBreak => theme::Container::Card,
            });

        let timer_text = widget::text(time_display).size(34);

        let counter_text = widget::text(fl!("completed-cycles", count = self.completed_pomodoros))
            .size(12);

        // Action Buttons Row
        let mut controls_row = widget::Row::new().spacing(8).align_y(Alignment::Center);

        match self.status {
            TimerStatus::Stopped => {
                let start_btn = widget::button::suggested(fl!("start"))
                    .on_press(Message::StartTimer)
                    .padding([6, 20]);
                controls_row = controls_row.push(start_btn);
            }
            TimerStatus::Running => {
                let pause_btn = widget::button::suggested(fl!("pause"))
                    .on_press(Message::PauseTimer)
                    .padding([6, 14]);
                let skip_btn = widget::button::text(fl!("skip"))
                    .on_press(Message::SkipPhase)
                    .padding([6, 10]);
                let reset_btn = widget::button::standard(fl!("reset"))
                    .on_press(Message::ResetTimer)
                    .padding([6, 12]);

                controls_row = controls_row.push(pause_btn).push(skip_btn).push(reset_btn);
            }
            TimerStatus::Paused => {
                let resume_btn = widget::button::suggested(fl!("resume"))
                    .on_press(Message::ResumeTimer)
                    .padding([6, 14]);
                let reset_btn = widget::button::standard(fl!("reset"))
                    .on_press(Message::ResetTimer)
                    .padding([6, 12]);

                controls_row = controls_row.push(resume_btn).push(reset_btn);
            }
        }

        let main_card_column = widget::Column::new()
            .spacing(10)
            .align_x(Alignment::Center)
            .push(mode_badge)
            .push(timer_text)
            .push(controls_row)
            .push(counter_text);

        let centered_card = widget::container(main_card_column)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .padding([8, 12]);

        // Panel Display Options Section
        let show_time_toggle = widget::settings::item(
            fl!("show-time-mode"),
            widget::toggler(self.config.show_time_only).on_toggle(Message::ToggleShowTimeOnly),
        );

        let display_section = widget::settings::section()
            .title(fl!("panel-display"))
            .add(show_time_toggle);

        // Sound Selection Dropdowns
        let work_sound_dropdown = widget::dropdown(
            &SoundProfile::ALL_NAMES,
            Some(self.config.work_sound.to_index()),
            Message::SelectWorkSound,
        );

        let break_sound_dropdown = widget::dropdown(
            &SoundProfile::ALL_NAMES,
            Some(self.config.break_sound.to_index()),
            Message::SelectBreakSound,
        );

        let work_sound_item = widget::settings::item(fl!("work-sound-label"), work_sound_dropdown);
        let break_sound_item = widget::settings::item(fl!("break-sound-label"), break_sound_dropdown);

        let test_audio_btn = widget::button::standard(if self.test_sound_playing {
            "⏹ Stop Test"
        } else {
            "▶ Test Audio"
        })
        .on_press(Message::ToggleTestSound)
        .padding([4, 12]);

        let test_sound_item = widget::settings::item(fl!("test-sound"), test_audio_btn);

        let audio_section = widget::settings::section()
            .title(fl!("ambient-noise"))
            .add(work_sound_item)
            .add(break_sound_item)
            .add(test_sound_item);

        let content = widget::Column::new()
            .spacing(12)
            .width(Length::Fill)
            .padding([4, 6])
            .push(centered_card)
            .push(widget::divider::horizontal::default())
            .push(display_section)
            .push(audio_section);

        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let timer_sub = if self.status == TimerStatus::Running {
            Subscription::run(|| {
                cosmic::iced::stream::channel(4, move |mut channel: futures::channel::mpsc::Sender<_>| async move {
                    let mut interval = tokio::time::interval(Duration::from_secs(1));
                    loop {
                        interval.tick().await;
                        _ = channel.send(Message::Tick).await;
                    }
                })
            })
        } else {
            Subscription::none()
        };

        Subscription::batch(vec![
            timer_sub,
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| Message::UpdateConfig(update.config)),
        ])
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::Tick => {
                if self.status == TimerStatus::Running {
                    if self.time_left_secs > 0 {
                        self.time_left_secs -= 1;
                    } else {
                        // Timer expired! Switch mode
                        match self.mode {
                            Mode::Work => {
                                self.completed_pomodoros += 1;
                                if self.completed_pomodoros % 4 == 0 {
                                    self.mode = Mode::LongBreak;
                                    self.time_left_secs = self.config.long_break_duration_mins * 60;
                                } else {
                                    self.mode = Mode::Break;
                                    self.time_left_secs = self.config.break_duration_mins * 60;
                                }

                                // Play configured break sound
                                self.audio.start(self.config.break_sound, self.config.volume_percent);
                            }
                            Mode::Break | Mode::LongBreak => {
                                self.mode = Mode::Work;
                                self.time_left_secs = self.config.work_duration_mins * 60;
                                // Play configured work sound
                                self.audio.start(self.config.work_sound, self.config.volume_percent);
                            }
                        }
                    }
                }
            }
            Message::StartTimer => {
                self.status = TimerStatus::Running;
                let sound = match self.mode {
                    Mode::Work => self.config.work_sound,
                    Mode::Break | Mode::LongBreak => self.config.break_sound,
                };
                self.audio.start(sound, self.config.volume_percent);
            }
            Message::PauseTimer => {
                self.status = TimerStatus::Paused;
                self.audio.stop();
            }
            Message::ResumeTimer => {
                self.status = TimerStatus::Running;
                let sound = match self.mode {
                    Mode::Work => self.config.work_sound,
                    Mode::Break | Mode::LongBreak => self.config.break_sound,
                };
                self.audio.start(sound, self.config.volume_percent);
            }
            Message::ResetTimer => {
                self.status = TimerStatus::Stopped;
                self.audio.stop();
                self.test_sound_playing = false;
                self.time_left_secs = match self.mode {
                    Mode::Work => self.config.work_duration_mins * 60,
                    Mode::Break => self.config.break_duration_mins * 60,
                    Mode::LongBreak => self.config.long_break_duration_mins * 60,
                };
            }
            Message::SkipPhase => {
                self.audio.stop();
                match self.mode {
                    Mode::Work => {
                        self.mode = Mode::Break;
                        self.time_left_secs = self.config.break_duration_mins * 60;
                        if self.status == TimerStatus::Running {
                            self.audio.start(self.config.break_sound, self.config.volume_percent);
                        }
                    }
                    Mode::Break | Mode::LongBreak => {
                        self.mode = Mode::Work;
                        self.time_left_secs = self.config.work_duration_mins * 60;
                        if self.status == TimerStatus::Running {
                            self.audio.start(self.config.work_sound, self.config.volume_percent);
                        }
                    }
                }
            }
            Message::SelectWorkSound(index) => {
                self.config.work_sound = SoundProfile::from_index(index);
                if self.status == TimerStatus::Running && self.mode == Mode::Work {
                    self.audio.start(self.config.work_sound, self.config.volume_percent);
                }
                self.save_config();
            }
            Message::SelectBreakSound(index) => {
                self.config.break_sound = SoundProfile::from_index(index);
                if self.status == TimerStatus::Running && self.mode != Mode::Work {
                    self.audio.start(self.config.break_sound, self.config.volume_percent);
                }
                self.save_config();
            }
            Message::ToggleShowTimeOnly(enabled) => {
                self.config.show_time_only = enabled;
                self.save_config();
            }
            Message::ToggleTestSound => {
                if self.test_sound_playing {
                    self.audio.stop();
                    self.test_sound_playing = false;
                } else {
                    let sound = match self.mode {
                        Mode::Work => {
                            if self.config.work_sound != SoundProfile::None {
                                self.config.work_sound
                            } else {
                                SoundProfile::BinauralAlpha
                            }
                        }
                        Mode::Break | Mode::LongBreak => {
                            if self.config.break_sound != SoundProfile::None {
                                self.config.break_sound
                            } else {
                                SoundProfile::BinauralTheta
                            }
                        }
                    };
                    self.audio.start(sound, self.config.volume_percent);
                    self.test_sound_playing = true;
                }
            }
            Message::UpdateConfig(config) => {
                self.config = config;
            }
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(380.0)
                        .min_width(320.0)
                        .min_height(280.0)
                        .max_height(700.0);
                    get_popup(popup_settings)
                }
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl AppModel {
    fn save_config(&self) {
        if let Some(ref handler) = self.config_handler {
            _ = self.config.write_entry(handler);
        }
    }
}

fn generate_panel_svg(
    show_time_only: bool,
    mode: Mode,
    status: TimerStatus,
    time_left_secs: u32,
) -> String {
    let mins = if time_left_secs == 0 {
        0
    } else {
        (time_left_secs + 59) / 60
    };

    if show_time_only {
        let text = format!("{mins}m");
        let (bg_fill, border_stroke, text_color) = match (mode, status) {
            (Mode::Work, TimerStatus::Running) => {
                ("rgba(235, 77, 75, 0.40)", "#ff6b6b", "#ffffff")
            }
            (Mode::Work, TimerStatus::Paused) => {
                ("rgba(250, 179, 135, 0.25)", "#fab387", "#fab387")
            }
            (Mode::Work, TimerStatus::Stopped) => {
                ("rgba(255, 255, 255, 0.08)", "rgba(255, 255, 255, 0.2)", "rgba(255, 255, 255, 0.85)")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Running) => {
                ("rgba(64, 192, 87, 0.40)", "#51cf66", "#ffffff")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Paused) => {
                ("rgba(250, 179, 135, 0.25)", "#fab387", "#fab387")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Stopped) => {
                ("rgba(255, 255, 255, 0.08)", "rgba(255, 255, 255, 0.2)", "rgba(255, 255, 255, 0.85)")
            }
        };

        format!(
            r#"<svg viewBox="0 0 38 24" width="38" height="24" xmlns="http://www.w3.org/2000/svg">
                <rect x="1.5" y="2" width="35" height="20" rx="5" ry="5" fill="{bg_fill}" stroke="{border_stroke}" stroke-width="1.2" />
                <text x="19" y="15.8" font-family="system-ui, -apple-system, sans-serif" font-weight="800" font-size="12" fill="{text_color}" text-anchor="middle">{text}</text>
            </svg>"#
        )
    } else {
        // Icon Only Mode
        let (icon_symbol, bg_fill, border_stroke) = match (mode, status) {
            (Mode::Work, TimerStatus::Running) => {
                ("🍅", "rgba(235, 77, 75, 0.40)", "#ff6b6b")
            }
            (Mode::Work, TimerStatus::Paused) => {
                ("🍅", "rgba(250, 179, 135, 0.25)", "#fab387")
            }
            (Mode::Work, TimerStatus::Stopped) => {
                ("🍅", "rgba(255, 255, 255, 0.08)", "rgba(255, 255, 255, 0.2)")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Running) => {
                ("☕", "rgba(64, 192, 87, 0.40)", "#51cf66")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Paused) => {
                ("☕", "rgba(250, 179, 135, 0.25)", "#fab387")
            }
            (Mode::Break | Mode::LongBreak, TimerStatus::Stopped) => {
                ("☕", "rgba(255, 255, 255, 0.08)", "rgba(255, 255, 255, 0.2)")
            }
        };

        format!(
            r#"<svg viewBox="0 0 28 24" width="28" height="24" xmlns="http://www.w3.org/2000/svg">
                <rect x="1.5" y="2" width="25" height="20" rx="5" ry="5" fill="{bg_fill}" stroke="{border_stroke}" stroke-width="1.2" />
                <text x="14" y="16.5" font-size="12" text-anchor="middle">{icon_symbol}</text>
            </svg>"#
        )
    }
}
