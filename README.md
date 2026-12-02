# ScreenRust

**A lightweight screen recorder and screenshot utility for Windows, built with Rust.**

ScreenRust combines screen recording, screenshot capture, and customizable desktop controls in a compact Windows application.

The project focuses on efficient screen capture, a responsive interface, low resource overhead, and straightforward everyday use.

## Features

### Screen Recording
- Capture an entire display or an application window.
- GPU-assisted capture using Windows Graphics Capture.
- H.264 and HEVC video encoding.
- Adjustable frame rate and video bitrate.
- Recording countdown and elapsed-time display.
- Live captured-frame counter.
- MP4 video output.

### Screenshots
- Capture a selected rectangular region.
- Capture the full primary display.
- Copy captured images to the clipboard.
- Save screenshots as PNG files.
- Configure a separate screenshot output directory.

### Desktop Interface
- Compact, movable, single-row toolbar.
- Windows system tray integration.
- Hide and restore the toolbar without closing the application.
- Four customizable color themes.
- Adjustable interface fonts and text size.
- Chinese, English, and Spanish interface options.
- Persistent application preferences.

### Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| Alt+Z | Start screen recording |
| Esc | Stop screen recording |
| F1 | Show the recording toolbar |
| Alt+A | Capture a selected region |

Shortcuts and other preferences can be configured in the application.

## Build from Source

### Requirements
- Windows
- Rust and Cargo
- Microsoft Visual C++ Build Tools
- Windows SDK

### Build

```powershell
git clone https://github.com/AJCnier/ScreenRust.git
cd ScreenRust
cargo build --release
```

The compiled application is located at:

`target/release/screenrust.exe`

### Run Tests

```powershell
cargo test
```

## Development Status

**Current version: v0.17.0**

ScreenRust is under active development.

The project has passed its Windows build and automated test workflow on GitHub Actions. Performance and hardware compatibility may vary depending on the Windows environment, GPU, and graphics drivers.

## Platform and Technology

- **Language:** Rust
- **Platform:** Microsoft Windows
- **Interface:** egui / eframe
- **Capture:** Windows Graphics Capture / Direct3D
- **Continuous Integration:** GitHub Actions

## Project Repository

https://github.com/AJCnier/ScreenRust

## License

No open-source license has been assigned yet.
