#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("ScreenRust016 is a Windows 10/11 desktop application. Build it on Windows.");
}

#[cfg(windows)]
mod windows_app {
    use std::path::{Path, PathBuf};
    use std::borrow::Cow;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{mpsc, Arc};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use eframe::egui;
    use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
    use windows_capture::encoder::{
        AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoSettingsBuilder,
        VideoSettingsSubType,
    };
    use windows_capture::frame::Frame;
    use windows_capture::graphics_capture_api::InternalCaptureControl;
    use windows_capture::monitor::Monitor;
    use windows_capture::settings::{
        ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
        MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
    };
    use windows_capture::window::Window;


    include!("windows_app/hotkeys.rs");
    include!("windows_app/tray.rs");
    include!("windows_app/shot_mode.rs");
    include!("windows_app/shortcuts.rs");
    include!("windows_app/screenshot.rs");
    include!("windows_app/recording.rs");
    include!("windows_app/paths.rs");
    include!("windows_app/language.rs");
    include!("windows_app/theme.rs");
    include!("windows_app/settings.rs");
    include!("windows_app/style.rs");
    include!("windows_app/toolbar.rs");
    include!("windows_app/app.rs");
    include!("windows_app/ui.rs");
    include!("windows_app/recording_actions.rs");
    include!("windows_app/tests.rs");
    pub fn launch() -> eframe::Result {
        let icon = egui::IconData {
            rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
            width: 64,
            height: 64,
        };
        let native = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(icon)
                .with_inner_size(COMPACT_SIZE)
                .with_decorations(false)
                .with_resizable(false)
                .with_always_on_top()
                .with_movable_by_background(true),
            ..Default::default()
        };
        eframe::run_native(
            "ScreenRust", native,
            Box::new(|cc| Ok(Box::new(ScreenRustApp::new(&cc.egui_ctx)))),
        )
    }
}

#[cfg(windows)]
fn main() -> eframe::Result {
    windows_app::launch()
}
