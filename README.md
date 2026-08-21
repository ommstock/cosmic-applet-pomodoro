# COSMIC Applet Pomodoro 🍅

A minimalist, native Pomodoro timer applet with generative ambient soundscapes and binaural beats for the **COSMIC™ desktop environment** on Pop!_OS / Linux, built with Rust, [`libcosmic`](https://github.com/pop-os/libcosmic), and native PipeWire/CPAL audio.

![COSMIC Pomodoro Applet](resources/icon.svg)

---

## ✨ Features

- 🍅 **Complete Pomodoro Workflow**: Configurable work sessions (default 25 min), short breaks (5 min), long breaks (15 min), and cycle counts.
- 🎧 **Generative Ambient Soundscapes & Binaural Beats**: Real-time mathematical audio synthesis directly via PipeWire (zero static samples):
  - **Work Profiles**: Focus Pink Noise, Deep Brown Noise, Binaural Theta Drone (6Hz focus), Alpha Calm (10Hz).
  - **Break Profiles**: Relaxing Ocean Waves, Soft Rain, Campfire Warmth, Wind Breeze.
  - **Independent selection**: Choose different sound profiles for Work and Break modes.
- 🎛️ **Customizable Panel Display**: Choose between Icon-only, Time-only (e.g. `25m`), or Combined badge with live progress.
- 🎨 **Native COSMIC Design**: Automatic adaptation to light/dark themes, system accent colors, panel height, and position.
- 🌐 **Multilingual (i18n)**: Fluent localizations included for English and Spanish.

---

## 📋 Prerequisites

Ensure you have the build dependencies and PipeWire development libraries installed:

```bash
sudo apt update
sudo apt install -y cargo rustc pkg-config libxkbcommon-dev libfontconfig1-dev libasound2-dev libpipewire-0.3-dev just
```

---

## 🛠️ Building & Installing

### 1. User Installation (Recommended — No Root Required)

```bash
# Clone the repository
git clone https://github.com/ommstock/cosmic-applet-pomodoro.git
cd cosmic-applet-pomodoro

# Build and install for current user
just install-user
```

*Or manually:*
```bash
cargo build --release
install -Dm0755 target/release/cosmic-applet-pomodoro ~/.local/bin/cosmic-applet-pomodoro
install -Dm0644 resources/app.desktop ~/.local/share/applications/com.system76.CosmicAppletPomodoro.desktop
install -Dm0644 resources/icon.svg ~/.local/share/icons/hicolor/scalable/apps/com.system76.CosmicAppletPomodoro.svg
```

### 2. System-wide Installation

```bash
sudo just install
```

---

## 🚀 Startup & Panel Integration (Auto-start)

Once added to your COSMIC panel, `cosmic-panel` automatically manages and launches the applet on startup and login.

### Graphical Setup (Settings)
1. Open **Settings** $\rightarrow$ **Desktop** $\rightarrow$ **Panel / Dock**.
2. Click **Configure Applets** on your active panel.
3. Select **Pomodoro Applet** from the list and add it to your panel.

---

## 📖 Usage Guide

| Action | Description |
| :--- | :--- |
| **Start / Pause** | Open the popup and click the large **Start (▶) / Pause (⏸)** button. |
| **Reset Session** | Click the **Reset (↺)** button to restore the current phase duration. |
| **Switch Phase** | Click directly on **Work**, **Short Break**, or **Long Break** tabs to jump to that mode. |
| **Sound Profiles** | Use the dropdowns in settings to select ambient soundscapes for Work and Break periods. |
| **Volume Control** | Adjust the ambient noise volume slider directly inside the applet popup. |

---

## 📜 License

Distributed under the **GPL-3.0-or-later** license.
