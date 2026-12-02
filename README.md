# ScreenRust

**A compact screen recorder and screenshot tool for Windows, built with Rust.**

ScreenRust combines display and window recording, screenshot capture, and a movable toolbar in one Windows desktop application. It uses Windows graphics capture APIs and supports configurable video output and interface preferences.

## Features

### Screen recording

- Capture a display or an application window.
- Capture frames through Windows Graphics Capture / Direct3D 11.
- Encode H.264 or HEVC video and save recordings as MP4.
- Configure target frame rate, bitrate, cursor visibility, and output directory.
- Start with a configurable countdown; display elapsed time and captured-frame count.
- Hide the toolbar while recording and restore it without interrupting capture.

### Screenshots

- Select a rectangular region of the screen or capture the full primary display.
- Copy screenshots to the clipboard and save them as PNG files.
- Choose a separate screenshot output directory.

### Interface

- Compact, single-row toolbar that can be moved on the desktop.
- Windows notification-area (system tray) integration.
- Four color themes and adjustable font and interface text size.
- Chinese, English, and Spanish interface options.
- Settings saved for future launches.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt+Z` | Start screen recording |
| `Esc` | Stop screen recording |
| `F1` | Show the toolbar |
| `Alt+A` | Capture a selected region |
| `Alt+Shift+A` | Capture the full primary display |

Some shortcuts can be changed in the settings. Global shortcuts may conflict with other applications.

## Build from source

### Requirements

- Windows
- [Rust and Cargo](https://www.rust-lang.org/tools/install) (MSVC toolchain)
- Microsoft C++ Build Tools and Windows SDK

### Clone and build

```powershell
git clone https://github.com/AJCnier/ScreenRust.git
cd ScreenRust
cargo build --release
```

Run the resulting executable:

```text
target\release\screenrust.exe
```

Run tests:

```powershell
cargo test
```

The repository also contains a GitHub Actions Windows build workflow.

## Project status

**Current version: 0.17.0**

The Windows GitHub Actions build and automated tests have passed for v0.17.0. Hardware acceleration, capture compatibility, CPU use, and memory use depend on the machine and have not been established by cross-device benchmarks. ScreenRust remains under development.

## Technology

- Rust
- egui / eframe
- Windows Graphics Capture and Direct3D 11
- Windows desktop integration APIs

## License

No license has been added to this repository. All rights are reserved unless a license is provided.
