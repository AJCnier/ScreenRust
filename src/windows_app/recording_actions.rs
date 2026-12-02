    impl ScreenRustApp {
        fn schedule_start(&mut self, ctx: &egui::Context) {
            if self.working || self.countdown_deadline.is_some() { return; }
            if self.sources.get(self.selection).is_none() {
                self.state = self.prefs.language.text("未选择录制目标。请点击刷新。").into();
                return;
            }
            if self.directory.trim().is_empty() {
                self.state = self.prefs.language.text("请填写 MP4 文件保存位置。").into();
                return;
            }
            self.save_current_settings();
            let seconds = self.prefs.countdown_seconds;
            if seconds == 0 {
                self.start(ctx);
            } else {
                self.capture_active.store(true, Ordering::Relaxed);
                self.countdown_deadline = Some(Instant::now() + Duration::from_secs(seconds as u64));
                self.state = format!("录制将在 {seconds} 秒后开始。可切换到目标窗口，或取消倒计时。");
            }
        }
        fn cancel_countdown(&mut self) {
            if self.countdown_deadline.take().is_some() {
                self.capture_active.store(false, Ordering::Relaxed);
                self.state = "已取消录制倒计时；没有启动捕获，也没有生成视频文件。".into();
            }
        }
        fn start(&mut self, ctx: &egui::Context) {
            if self.working { return; }
            self.countdown_deadline = None;
            self.capture_active.store(false, Ordering::Relaxed);
            let Some(source) = self.sources.get(self.selection) else {
                self.state = self.prefs.language.text("未选择录制目标。请点击刷新。").into();
                return;
            };
            let directory = PathBuf::from(self.directory.trim());
            let file = match output_path(&directory) {
                Ok(file) => file,
                Err(e) => { self.state = e; return; }
            };
            self.last_elapsed = Duration::ZERO;
            self.frame_count.store(0, Ordering::Relaxed); // reuse the existing atomic allocation
            let config = Config {
                output: file, frame_rate: self.frame_rate,
                bitrate_mbps: self.bitrate_mbps, codec: self.codec,
                cursor: self.cursor, frames: self.frame_count.clone(),
            };
            let target = source.target;
            let (cmd_tx, cmd_rx) = mpsc::channel();
            let event_tx = self.event_sender.clone();
            let repaint = ctx.clone();
            thread::spawn(move || run_recording(target, config, cmd_rx, event_tx, repaint));
            self.cmd_sender = Some(cmd_tx);
            self.working = true;
            self.capture_active.store(true, Ordering::Relaxed);
            self.stopping = false;
            self.start_time = None;
            self.state = self.prefs.language.text("正在启动 Windows 录制...").into();
        }
        fn stop(&mut self) {
            if !self.working || self.stopping { return; }
            if let Some(tx) = &self.cmd_sender { let _ = tx.send(Command::Stop); }
            self.stopping = true;
            self.state = self.prefs.language.text("正在停止录制并完成 MP4 保存...").into();
        }
        fn drain_events(&mut self, ctx: &egui::Context) {
            while let Ok(event) = self.event_receiver.try_recv() {
                match event {
                    Event::Started(path) => {
                        self.start_time = Some(Instant::now());
                        self.last_elapsed = Duration::ZERO;
                        self.state = format!("正在录制：{}", path.display());
                        if !self.stopping { self.hide_toolbar(ctx); }
                    }
                    Event::ScreenshotReady(mode, result) => {
                        if self.mode != UiMode::ScreenshotPending { continue; }
                        match result {
                            Ok(image) => match mode {
                                ScreenshotMode::Region => {
                                    let texture = ctx.load_texture("screenrust013-freeze",
                                        egui::ColorImage::from_rgba_unmultiplied(
                                            [image.width as usize, image.height as usize], &image.rgba),
                                        egui::TextureOptions::LINEAR);
                                    self.shot = Some(image);
                                    self.shot_texture = Some(texture);
                                    self.shot_anchor = None;
                                    self.shot_cursor = None;
                                    self.mode = UiMode::Screenshot;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Title("ScreenRust".into()));
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                                }
                                ScreenshotMode::Fullscreen => {
                                    let (status, path) = finish_screenshot(&image, ScreenshotMode::Fullscreen, Path::new(&self.screenshot_directory));
                                    self.state = status;
                                    self.last_screenshot = path;
                                    self.exit_screenshot(ctx);
                                }
                            },
                            Err(error) => {
                                self.state = error;
                                self.exit_screenshot(ctx);
                            }
                        }
                    }
                    Event::Finished(result) => {
                        self.working = false;
                        self.capture_active.store(false, Ordering::Relaxed);
                        self.stopping = false;
                        self.last_elapsed = self.start_time.map(|t| t.elapsed()).unwrap_or_default();
                        self.start_time = None;
                        self.cmd_sender = None;
                        if !self.close_when_finished && !matches!(self.mode, UiMode::Screenshot | UiMode::ScreenshotPending) {
                            self.show_toolbar(ctx);
                        }
                        match result {
                            Ok(path) => {
                                self.state = format!("已保存 MP4：{}", path.display());
                                self.last_file = Some(path);
                            }
                            Err(e) => self.state = format!("录制失败：{e}"),
                        }
                    }
                }
            }
        }
    }
