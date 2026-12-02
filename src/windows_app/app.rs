    struct ScreenRustApp {
        sources: Vec<Source>,
        selection: usize,
        source_key: String,
        directory: String,
        screenshot_directory: String,
        shortcuts: ShortcutSettings,
        shortcut_update: mpsc::Sender<ShortcutSettings>,
        frame_rate: u32,
        bitrate_mbps: u32,
        codec: Codec,
        cursor: bool,
        working: bool,
        stopping: bool,
        countdown_deadline: Option<Instant>,
        start_time: Option<Instant>,
        frame_count: Arc<AtomicU64>,
        cmd_sender: Option<mpsc::Sender<Command>>,
        event_sender: mpsc::Sender<Event>,
        event_receiver: mpsc::Receiver<Event>,
        state: String,
        last_file: Option<PathBuf>,
        prefs: Preferences,
        actual_font: String,
        mode: UiMode,
        close_when_finished: bool,
        exit_authorized: bool,
        tray: Option<tray_port::Controller>,
        tray_error: Option<String>,
        toolbar_hidden: bool,
        last_elapsed: Duration,
        hotkeys: mpsc::Receiver<Hotkey>,
        hotkey_alive: Arc<AtomicBool>,
        capture_active: Arc<AtomicBool>,
        shot: Option<ShotPixels>,
        screenshot_restore_hidden: bool,
        shot_texture: Option<egui::TextureHandle>,
        shot_anchor: Option<egui::Pos2>,
        shot_cursor: Option<egui::Pos2>,
        last_screenshot: Option<PathBuf>,
        capture_exclusion_attempted: bool,
        first_frame_style_sync: bool,
        settings_snapshot: Option<SavedSettings>,
        settings_error: Option<String>,
        toolbar_position: Option<egui::Pos2>,
        toolbar_moved: bool,
        first_frame_position_sync: bool,
        settings_width_cap: Option<f32>,
    }

    impl ScreenRustApp {
        fn new(ctx: &egui::Context) -> Self {
            let saved = load_saved_settings();
            let prefs = saved.prefs;
            let toolbar_position = saved.toolbar_position.map(|(x,y)| egui::pos2(x,y));
            let actual_font = setup_font(ctx, prefs.font);
            apply_style(ctx, prefs.theme, prefs.font_size);
            let (tx, rx) = mpsc::channel();
            let key_alive = Arc::new(AtomicBool::new(true));
            let capture_active = Arc::new(AtomicBool::new(false));
            let (hotkeys, shortcut_update) = win_keys::spawn(
                ctx.clone(), key_alive.clone(), capture_active.clone(), saved.shortcuts);
            let (tray, tray_error) = match tray_port::Controller::new(ctx, prefs.language) {
                Ok(tray) => (Some(tray), None),
                Err(error) => (None, Some(error)),
            };
            let sources = available_sources();
            let selection = if saved.target_key.is_empty() { 0 }
                else { sources.iter().position(|s| s.key == saved.target_key).unwrap_or(sources.len()) };
            let state = if !saved.target_key.is_empty() && selection == sources.len() {
                prefs.language.text("上次录制目标已关闭或已断开，请打开设置重新选择。").into()
            } else { prefs.language.text("录制参数已载入。").into() };
            let state = match &tray_error {
                Some(error) => format!("系统托盘不可用：{error}；X 将执行安全退出以避免窗口丢失。"),
                None => state,
            };
            Self {
                sources, selection, source_key: saved.target_key,
                directory: saved.directory,
                screenshot_directory: saved.screenshot_directory,
                shortcuts: saved.shortcuts, shortcut_update,
                frame_rate: saved.frame_rate, bitrate_mbps: saved.bitrate_mbps,
                codec: saved.codec, cursor: saved.cursor,
                working: false, stopping: false,
                countdown_deadline: None, start_time: None,
                frame_count: Arc::new(AtomicU64::new(0)),
                cmd_sender: None, event_sender: tx, event_receiver: rx,
                state, last_file: None, prefs, actual_font, mode: UiMode::Compact,
                close_when_finished: false,
                exit_authorized: false,
                tray, tray_error,
                toolbar_hidden: false, last_elapsed: Duration::ZERO,
                hotkeys, hotkey_alive: key_alive, capture_active,
                shot: None, screenshot_restore_hidden: false,
                shot_texture: None, shot_anchor: None,
                shot_cursor: None, last_screenshot: None,
                capture_exclusion_attempted: false,
                first_frame_style_sync: true,
                settings_snapshot: None,
                settings_error: None,
                toolbar_position,
                toolbar_moved: false,
                first_frame_position_sync: true,
                settings_width_cap: None,
            }
        }
        fn captured_settings(&self) -> SavedSettings {
            SavedSettings {
                prefs: self.prefs,
                target_key: self.sources.get(self.selection).map(|s| s.key.clone())
                    .unwrap_or_else(|| self.source_key.clone()),
                directory: self.directory.clone(),
                screenshot_directory: self.screenshot_directory.clone(),
                shortcuts: self.shortcuts,
                frame_rate: self.frame_rate,
                bitrate_mbps: self.bitrate_mbps,
                codec: self.codec,
                cursor: self.cursor,
                toolbar_position: self.toolbar_position.map(|pos| (pos.x,pos.y)),
            }
        }
        fn save_current_settings(&mut self) {
            let data = self.captured_settings();
            self.source_key.clone_from(&data.target_key);
            if let Err(err) = save_saved_settings(&data) {
                self.state = format!("保存默认设置失败：{err}");
            }
        }
        fn set_preference(&mut self, ctx: &egui::Context, old: Preferences) {
            if self.prefs.font != old.font {
                self.actual_font = setup_font(ctx, self.prefs.font);
            }
            if self.prefs.theme != old.theme || (self.prefs.font_size-old.font_size).abs() > 0.01 {
                apply_style(ctx, self.prefs.theme, self.prefs.font_size);
            }
        }
        fn enter_settings(&mut self, ctx: &egui::Context) {
            if self.mode == UiMode::Settings { return; }
            self.settings_snapshot = Some(self.captured_settings());
            self.settings_error = None;
            self.switch_mode(ctx, UiMode::Settings);
        }
        fn restore_settings(&mut self, ctx: &egui::Context, saved: SavedSettings) {
            let old = self.prefs;
            self.prefs = saved.prefs;
            self.source_key = saved.target_key;
            self.selection = self.sources.iter().position(|source| source.key == self.source_key)
                .unwrap_or(self.sources.len());
            self.directory = saved.directory;
            self.screenshot_directory = saved.screenshot_directory;
            self.shortcuts = saved.shortcuts;
            self.frame_rate = saved.frame_rate;
            self.bitrate_mbps = saved.bitrate_mbps;
            self.codec = saved.codec;
            self.cursor = saved.cursor;
            self.toolbar_position = saved.toolbar_position.map(|(x,y)| egui::pos2(x,y));
            self.set_preference(ctx, old);
        }
        fn cancel_settings(&mut self, ctx: &egui::Context) {
            if let Some(snapshot) = self.settings_snapshot.take() {
                self.restore_settings(ctx, snapshot);
            }
            self.settings_error = None;
            self.switch_mode(ctx, UiMode::Compact);
        }
        fn confirm_settings(&mut self, ctx: &egui::Context) {
            if self.screenshot_directory.trim().is_empty() {
                self.settings_error = Some(match self.prefs.language {
                    Language::Chinese => "截图目录不能为空".to_owned(),
                    Language::English => "Screenshot output folder cannot be empty".to_owned(),
                    Language::Spanish => "La carpeta de capturas no puede estar vacía".to_owned(),
                });
                return;
            }
            let saved = self.captured_settings();
            match save_saved_settings(&saved) {
                Ok(()) => {
                    self.source_key = saved.target_key;
                    let _ = self.shortcut_update.send(saved.shortcuts);
                    if let Some(tray) = &self.tray { tray.update_language(self.prefs.language); }
                    self.settings_snapshot = None;
                    self.settings_error = None;
                    self.switch_mode(ctx, UiMode::Compact);
                }
                Err(error) => {
                    self.settings_error = Some(format!("{}: {error}", self.prefs.language.text("配置保存失败")));
                }
            }
        }
        fn ensure_startup_style(&mut self, ctx: &egui::Context) {
            if self.first_frame_style_sync {
                apply_style(ctx, self.prefs.theme, self.prefs.font_size);
                self.first_frame_style_sync = false;
            }
            let is_correct = ctx.style().text_styles
                .get(&egui::TextStyle::Body)
                .is_some_and(|font| (font.size - self.prefs.font_size).abs() < 0.01);
            if !is_correct { apply_style(ctx, self.prefs.theme, self.prefs.font_size); }
        }
        fn capture_toolbar_location(&mut self, ctx: &egui::Context) {
            if self.mode != UiMode::Compact || self.toolbar_hidden { return; }
            if let Some(pos) = ctx.input(|i| i.viewport().outer_rect.map(|rect| rect.min)) {
                if pos.x.is_finite() && pos.y.is_finite() {
                    if self.toolbar_position.is_none() || self.toolbar_moved {
                        self.toolbar_position = Some(pos);
                    }
                }
            }
            if self.toolbar_moved && !ctx.input(|i| i.pointer.any_down()) {
                self.toolbar_moved = false;
                self.save_current_settings();
            }
        }
        fn restore_toolbar_location(&self, ctx: &egui::Context) {
            if let Some(pos) = self.toolbar_position {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
            }
        }
        fn current_settings_width_limit(ctx: &egui::Context) -> f32 {
            let width = ctx.input(|i| i.viewport().monitor_size.map(|size| size.x))
                .filter(|width| width.is_finite() && *width > 0.0)
                .unwrap_or_else(|| win_keys::primary_work_area().0 /
                    ctx.pixels_per_point().max(1.0));
            settings_max_inner_width(width)
        }

        fn enforce_settings_width_limit(&mut self, ctx: &egui::Context) {
            let cap = Self::current_settings_width_limit(ctx);
            if self.settings_width_cap
                .is_none_or(|old| (old - cap).abs() > 0.5) {
                ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(
                    egui::vec2(cap, 10_000.0)));
                self.settings_width_cap = Some(cap);
            }
            let current = ctx.input(|i| i.viewport().inner_rect.map(|r| r.size()));
            if let Some(size) = current {
                if size.x > cap + 0.5 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                        egui::vec2(cap, size.y)));
                }
            }
        }

        fn switch_mode(&mut self, ctx: &egui::Context, new_mode: UiMode) {
            if self.mode == new_mode { return; }
            self.mode = new_mode;
            let settings = new_mode == UiMode::Settings;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(settings));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(settings));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                if settings { egui::viewport::WindowLevel::Normal }
                else { egui::viewport::WindowLevel::AlwaysOnTop }
            ));
            if settings {
                self.enforce_settings_width_limit(ctx);
                let width = SETTINGS_SIZE[0].min(Self::current_settings_width_limit(ctx));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                    egui::vec2(width, SETTINGS_SIZE[1])));
            } else {
                self.settings_width_cap = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(
                    egui::vec2(10_000.0, 10_000.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                    egui::vec2(COMPACT_SIZE[0], COMPACT_SIZE[1])));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                if settings { format!("ScreenRust 017 · {} · {} 0.17.0", self.prefs.language.text("设置"), self.prefs.language.text("版本")) }
                else { "ScreenRust".into() }
            ));
            if !settings { self.restore_toolbar_location(ctx); }
        }

        fn dock_lower_right(&self, ctx: &egui::Context) {
            let (right, bottom) = win_keys::primary_work_area();
            let scale = ctx.pixels_per_point().max(1.0);
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                (right / scale - COMPACT_SIZE[0] - 10.0).max(0.0),
                (bottom / scale - COMPACT_SIZE[1] - 10.0).max(0.0),
            )));
        }
        fn minimize_to_tray(&mut self, ctx: &egui::Context) {
            if self.tray.is_none() {
                self.state = self.tray_error.clone().unwrap_or_else(||
                    "系统托盘未创建；执行安全退出。".to_owned());
                self.request_real_exit(ctx);
                return;
            }
            if self.mode == UiMode::Settings { self.cancel_settings(ctx); }
            if self.mode != UiMode::Compact { return; }
            self.toolbar_hidden = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        fn process_tray_actions(&mut self, ctx: &egui::Context) {
            let mut actions = Vec::new();
            if let Some(tray) = &self.tray {
                while let Ok(action) = tray.rx.try_recv() { actions.push(action); }
            }
            for action in actions {
                match action {
                    tray_port::Action::Show => self.show_toolbar(ctx),
                    tray_port::Action::Settings => {
                        self.show_toolbar(ctx);
                        self.enter_settings(ctx);
                    }
                    tray_port::Action::Folder => {
                        let was_hidden = self.toolbar_hidden;
                        self.open_output_folder();
                        if was_hidden { self.minimize_to_tray(ctx); }
                    }
                    tray_port::Action::Quit => self.request_real_exit(ctx),
                }
            }
        }
        fn request_real_exit(&mut self, ctx: &egui::Context) {
            if self.countdown_deadline.is_some() { self.cancel_countdown(); }
            if self.working {
                self.close_when_finished = true;
                self.stop();
                self.show_toolbar(ctx);
                self.state = self.prefs.language.text("正在停止录制并完成 MP4 保存...").to_owned();
            } else {
                self.exit_authorized = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        fn hide_toolbar(&mut self, ctx: &egui::Context) {
            if self.mode == UiMode::Settings { self.switch_mode(ctx, UiMode::Compact); }
            if self.mode != UiMode::Compact { return; }
            self.dock_lower_right(ctx);
            self.toolbar_hidden = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        fn show_toolbar(&mut self, ctx: &egui::Context) {
            if matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                self.shot = None;
                self.shot_texture = None;
                self.shot_anchor = None;
                self.shot_cursor = None;
                self.mode = UiMode::Compact;
            }
            if self.mode == UiMode::Settings { self.switch_mode(ctx, UiMode::Compact); }
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(COMPACT_SIZE[0],COMPACT_SIZE[1])));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::viewport::WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(egui::ViewportCommand::Title("ScreenRust".into()));
            self.restore_toolbar_location(ctx);
            self.toolbar_hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        fn screenshot_begin(&mut self, ctx: &egui::Context, mode: ScreenshotMode) {
            if self.stopping || self.countdown_deadline.is_some()
                || matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) { return; }
            self.screenshot_restore_hidden = self.toolbar_hidden;
            self.capture_active.store(true, Ordering::Relaxed);
            self.mode = UiMode::ScreenshotPending;
            self.toolbar_hidden = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title("ScreenRust".into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            let tx = self.event_sender.clone();
            let ctx = ctx.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(270));
                let result = take_primary_screenshot();
                let _ = tx.send(Event::ScreenshotReady(mode, result));
                win_keys::show_when_hotkey();
                ctx.request_repaint();
            });
        }
        fn screenshot_ui(&mut self, ctx: &egui::Context) {
            let Some((width,height)) = self.shot.as_ref().map(|image| (image.width,image.height)) else { return; };
            let texture_id = self.shot_texture.as_ref().map(|t| t.id());
            let mut finished_crop = None;
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                let rect = ui.max_rect();
                if let Some(id) = texture_id {
                    ui.painter().image(id, rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),egui::Color32::WHITE);
                }
                let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
                if response.drag_started() { self.shot_anchor = response.interact_pointer_pos(); }
                if response.dragged() { self.shot_cursor = response.interact_pointer_pos(); }
                if let (Some(a),Some(b)) = (self.shot_anchor,self.shot_cursor) {
                    let sel = egui::Rect::from_two_pos(a,b);
                    ui.painter().rect_stroke(sel,0.0,egui::Stroke::new(2.0_f32,egui::Color32::YELLOW),egui::StrokeKind::Middle);
                }
                if response.drag_stopped() {
                    finished_crop = Some(self.shot_anchor.zip(response.interact_pointer_pos())
                        .and_then(|(a,b)| screenshot_crop(rect,a,b,width,height)));
                }
            });
            if let Some(selected) = finished_crop {
                if let (Some(image), Some(area)) = (&self.shot, selected) {
                    match crop_image(image, area) {
                        Ok(cropped) => {
                            let (status, path) = finish_screenshot(&cropped, ScreenshotMode::Region, Path::new(&self.screenshot_directory));
                            self.state = status;
                            self.last_screenshot = path;
                        }
                        Err(err) => self.state = err,
                    }
                } else {
                    self.state = "截图已取消：框选区域太小。".into();
                }
                self.exit_screenshot(ctx);
            }
        }
        fn exit_screenshot(&mut self, ctx: &egui::Context) {
            self.shot = None;
            self.shot_texture = None;
            self.shot_anchor = None;
            self.shot_cursor = None;
            self.mode = UiMode::Compact;
            self.show_toolbar(ctx);
            if self.screenshot_restore_hidden && !self.stopping {
                if self.working { self.hide_toolbar(ctx); }
                else { self.minimize_to_tray(ctx); }
            }
            self.screenshot_restore_hidden = false;
            if !self.working && self.countdown_deadline.is_none() {
                self.capture_active.store(false, Ordering::Relaxed);
            }
        }
        fn handle_hotkeys(&mut self, ctx: &egui::Context) {
            while let Ok(key) = self.hotkeys.try_recv() {
                match key {
                    Hotkey::Show => {
                        if self.mode == UiMode::Settings { self.cancel_settings(ctx); }
                        self.show_toolbar(ctx)
                    },
                    Hotkey::Stop => {
                        if !self.working && self.countdown_deadline.is_none() &&
                            !matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                            continue;
                        }
                        if self.mode == UiMode::Settings { self.cancel_settings(ctx); }
                        if matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                            self.exit_screenshot(ctx);
                            if self.working { self.stop(); self.show_toolbar(ctx); }
                        } else if self.countdown_deadline.is_some() {
                            self.cancel_countdown(); self.show_toolbar(ctx);
                        } else if self.working {
                            self.stop(); self.show_toolbar(ctx);
                        }
                    },
                    Hotkey::StartRecord => {
                        if !self.working && self.countdown_deadline.is_none() &&
                            !self.stopping && !matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                            if self.mode == UiMode::Settings { self.cancel_settings(ctx); }
                            self.schedule_start(ctx);
                        }
                    },
                    Hotkey::ScreenshotRegion => self.screenshot_begin(ctx, ScreenshotMode::Region),
                    Hotkey::ScreenshotFullscreen => self.screenshot_begin(ctx, ScreenshotMode::Fullscreen),
                }
            }
        }

        fn open_screenshot_folder(&mut self) {
            if self.screenshot_directory.trim().is_empty() {
                self.state = "请填写截图保存目录。".into();
                return;
            }
            let folder = PathBuf::from(self.screenshot_directory.trim());
            if let Err(err) = std::fs::create_dir_all(&folder) {
                self.state = format!("无法建立截图文件夹：{err}");
                return;
            }
            if let Err(err) = std::process::Command::new("explorer.exe").arg(&folder).spawn() {
                self.state = format!("无法打开截图目录：{err}");
            }
        }

        fn open_output_folder(&mut self) {
            let folder = PathBuf::from(self.directory.trim());
            if self.directory.trim().is_empty() {
                self.state = "请先在设置界面填写保存目录。".into();
                return;
            }
            if let Err(err) = std::fs::create_dir_all(&folder) {
                self.state = format!("无法创建录制目录：{err}");
                return;
            }
            if let Err(err) = std::process::Command::new("explorer.exe").arg(&folder).spawn() {
                self.state = format!("打开录制文件夹失败：{err}");
            }
        }

    }


    impl Drop for ScreenRustApp {
        fn drop(&mut self) {
            self.hotkey_alive.store(false, Ordering::Relaxed);
            self.capture_active.store(false, Ordering::Relaxed);
        }
    }

    impl eframe::App for ScreenRustApp {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            self.ensure_startup_style(ctx);
            let was_first_frame = self.first_frame_position_sync;
            if was_first_frame {
                self.first_frame_position_sync = false;
                self.restore_toolbar_location(ctx);
            }
            if ctx.input(|i| i.viewport().close_requested()) && !self.exit_authorized {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if self.mode == UiMode::Settings { self.cancel_settings(ctx); }
                else if self.mode == UiMode::Compact { self.minimize_to_tray(ctx); }
                else { self.exit_screenshot(ctx); }
            }
            if !was_first_frame { self.capture_toolbar_location(ctx); }
            if !self.capture_exclusion_attempted {
                self.capture_exclusion_attempted = win_keys::exclude_own_window("ScreenRust");
            }
            self.process_tray_actions(ctx);
            self.handle_hotkeys(ctx);
            self.drain_events(ctx);
            if self.mode == UiMode::Settings {
                self.enforce_settings_width_limit(ctx);
            }
            if self.close_when_finished && !self.working {
                self.close_when_finished = false;
                self.exit_authorized = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if let Some(deadline) = self.countdown_deadline {
                if countdown_remaining(deadline, Instant::now()) == 0 {
                    self.countdown_deadline = None;
                    self.start(ctx);
                }
            }
            match self.mode {
                UiMode::Compact => self.compact_ui(ctx),
                UiMode::Settings => self.settings_ui(ctx),
                UiMode::Screenshot => self.screenshot_ui(ctx),
                UiMode::ScreenshotPending => {},
            }
            if self.countdown_deadline.is_some() {
                ctx.request_repaint_after(Duration::from_millis(75));
            } else if matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                ctx.request_repaint_after(Duration::from_millis(150));
            } else if self.working {
                ctx.request_repaint_after(Duration::from_millis(if self.toolbar_hidden { 400 } else { 150 }));
            }
        }
    }

