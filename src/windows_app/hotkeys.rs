    mod win_keys {
        use super::*;
        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
        #[repr(C)]
        #[derive(Default)]
        struct LocalTime { year: u16, month: u16, weekday: u16, day: u16, hour: u16, minute: u16, second: u16, millis: u16 }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(time: *mut LocalTime);
            fn ReplaceFileW(
                replaced: *const u16, replacement: *const u16,
                backup: *const u16, flags: u32,
                exclude: *mut std::ffi::c_void, reserved: *mut std::ffi::c_void,
            ) -> i32;
        }
        pub(super) fn screenshot_timestamp() -> String {
            let mut t = LocalTime::default();
            unsafe { GetLocalTime(&mut t); }
            format!("{:04}{:02}{:02}_{:02}{:02}{:02}",t.year,t.month,t.day,t.hour,t.minute,t.second)
        }
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
            fn SystemParametersInfoW(action: u32, param: u32, pv: *mut Rect, flags: u32) -> i32;
            fn GetSystemMetrics(index: i32) -> i32;
            fn FindWindowW(class: *const u16, name: *const u16) -> isize;
            fn ShowWindow(hwnd: isize, command: i32) -> i32;
            fn SetWindowDisplayAffinity(hwnd: isize, affinity: u32) -> i32;
        }
        pub(super) fn replace_settings_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
            if !destination.exists() { return std::fs::rename(temporary, destination); }
            use std::os::windows::ffi::OsStrExt;
            let dest: Vec<u16> = destination.as_os_str().encode_wide().chain(Some(0)).collect();
            let temp: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
            let ok = unsafe { ReplaceFileW(
                dest.as_ptr(), temp.as_ptr(), std::ptr::null(),
                0, std::ptr::null_mut(), std::ptr::null_mut())
            };
            if ok != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
        }
        fn down(key: i32) -> bool { (unsafe { GetAsyncKeyState(key) } as u16 & 0x8000) != 0 }
        pub(super) fn primary_work_area() -> (f32, f32) {
            let mut r = Rect::default();
            if unsafe { SystemParametersInfoW(0x0030, 0, &mut r, 0) } != 0 {
                return (r.right.max(0) as f32, r.bottom.max(0) as f32);
            }
            (unsafe { GetSystemMetrics(0) } as f32, unsafe { GetSystemMetrics(1) } as f32)
        }
        fn wide(value: &str) -> Vec<u16> { value.encode_utf16().chain(std::iter::once(0)).collect() }
        pub(super) fn show_when_hotkey() {
            let title = wide("ScreenRust");
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            if hwnd != 0 { unsafe { ShowWindow(hwnd, 5); } }
        }
        pub(super) fn exclude_own_window(title: &str) -> bool {
            let title = wide(title);
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            hwnd != 0 && unsafe { SetWindowDisplayAffinity(hwnd, 0x00000011) } != 0
        }
        pub(super) fn spawn(ctx: egui::Context, alive: Arc<AtomicBool>,
            capture_active: Arc<AtomicBool>, initial: ShortcutSettings
        ) -> (mpsc::Receiver<Hotkey>, mpsc::Sender<ShortcutSettings>) {
            let (tx, rx) = mpsc::channel();
            let (settings_tx, settings_rx) = mpsc::channel();
            thread::spawn(move || {
                let mut shortcuts = initial;
                let mut prev_f1 = false;
                let mut prev_stop = false;
                let mut prev_region = false;
                let mut prev_fullscreen = false;
                let mut prev_record = false;
                while alive.load(Ordering::Relaxed) {
                    while let Ok(value) = settings_rx.try_recv() { shortcuts = value; }
                    let f1 = down(0x70); // F1 always shows toolbar
                    let alt = down(0x12);
                    let shift = down(0x10);
                    let ctrl = down(0x11);
                    let stop = capture_active.load(Ordering::Relaxed) && match shortcuts.stop {
                        StopKey::Escape => down(0x1B),
                        StopKey::CtrlShiftS => ctrl && shift && !alt && down(0x53),
                    };
                    let region = match shortcuts.region {
                        RegionKey::AltA => alt && !shift && !ctrl && down(0x41),
                        RegionKey::AltQ => alt && !shift && !ctrl && down(0x51),
                    };
                    let fullscreen = alt && shift && !ctrl && down(0x41);
                    let record = match shortcuts.record {
                        RecordKey::AltZ => alt && !shift && !ctrl && down(0x5A),
                        RecordKey::CtrlAltR => ctrl && alt && !shift && down(0x52),
                    };
                    for (fresh, action) in [
                        (f1 && !prev_f1, Hotkey::Show),
                        (stop && !prev_stop, Hotkey::Stop),
                        (region && !prev_region, Hotkey::ScreenshotRegion),
                        (fullscreen && !prev_fullscreen, Hotkey::ScreenshotFullscreen),
                        (record && !prev_record, Hotkey::StartRecord),
                    ] {
                        if fresh {
                            let _ = tx.send(action);
                            if matches!(action, Hotkey::Show | Hotkey::Stop |
                                Hotkey::ScreenshotRegion | Hotkey::ScreenshotFullscreen |
                                Hotkey::StartRecord) {
                                show_when_hotkey();
                            }
                            ctx.request_repaint();
                        }
                    }
                    prev_f1 = f1;
                    prev_stop = stop;
                    prev_region = region;
                    prev_fullscreen = fullscreen;
                    prev_record = record;
                    let interval = if capture_active.load(Ordering::Relaxed) { 35 } else { 80 };
                    thread::sleep(Duration::from_millis(interval));
                }
            });
            (rx, settings_tx)
        }
    }

