# COSMIC Applet Pomodoro 🍅

A minimalist Pomodoro timer applet with soothing ambient white noise for the [COSMIC™ desktop environment](https://github.com/pop-os/cosmic-epoch) built with Rust and [`libcosmic`](https://github.com/pop-os/libcosmic).

---

## Features

- 🍅 **Pomodoro Workflow:** 25 min work sessions, 5 min short breaks, 15 min long breaks (configurable).
- 🌊 **Ambient White Noise:** Subtle, soothing pink/brown noise generated on-the-fly during break periods to help you relax without harsh static.
- 🎨 **Native COSMIC Design:** Clean dark/light theme integration in the top panel with live countdown badges.
- 🌐 **Multilingual (i18n):** Fluent localizations for English and Spanish.

---

## Building and Running

### Prerequisites

Make sure you have Rust installed:

```bash
sudo apt install -y cargo rustc pkg-config libxkbcommon-dev libfontconfig1-dev
```

### Build & Test

```bash
# Debug build
cargo build

# Run directly
cargo run --release
```

---

## Installation

### User Installation (no root required)

```bash
# Build release
cargo build --release

# Copy binary, desktop entry and icons
mkdir -p ~/.local/bin ~/.local/share/applications ~/.local/share/icons/hicolor/scalable/apps
cp target/release/cosmic-applet-pomodoro ~/.local/bin/
cp target/xdgen/app.desktop ~/.local/share/applications/com.system76.CosmicAppletPomodoro.desktop
cp resources/icon.svg ~/.local/share/icons/hicolor/scalable/apps/com.system76.CosmicAppletPomodoro.svg
```

### System Installation (via Just)

```bash
sudo just install
```

---

## License

GPL-3.0-or-later
