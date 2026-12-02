    impl ScreenRustApp {
        fn compact_ui(&mut self, ctx: &egui::Context) {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(15, 23, 42)).inner_margin(egui::Margin::same(4)))
                .show(ctx, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(3.0, 0.0);
                    ui.horizontal(|ui| {
                        let grip = ui.add_sized([12.0, TOOL_ICON_SIZE],
                            egui::Label::new(egui::RichText::new("⋮").size(15.0)
                                .color(egui::Color32::WHITE)).sense(egui::Sense::drag()))
                            .on_hover_text(self.prefs.language.text("拖动移动控制条"));
                        if grip.drag_started() {
                            self.toolbar_moved = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        let left_font = self.prefs.font_size.clamp(14.0, 18.0);
                        let elapsed = self.start_time.map(|t| t.elapsed().as_secs()).unwrap_or(self.last_elapsed.as_secs());
                        let display = if let Some(deadline) = self.countdown_deadline {
                            format!("00:00:{:02}", countdown_remaining(deadline, Instant::now()))
                        } else { format!("{:02}:{:02}:{:02}", elapsed/3600, (elapsed/60)%60, elapsed%60) };
                        let time = ui.add_sized([85.0, TOOL_ICON_SIZE],
                            egui::Label::new(egui::RichText::new(display).size(left_font).color(egui::Color32::WHITE).monospace())
                                .sense(egui::Sense::drag()))
                            .on_hover_text(display_status(self.prefs.language, &self.state));
                        if time.drag_started() {
                            self.toolbar_moved = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        let frames = self.frame_count.load(Ordering::Relaxed);
                        let count = ui.add_sized([77.0, TOOL_ICON_SIZE],
                            egui::Label::new(egui::RichText::new(format!("{frames} {}", self.prefs.language.text("帧"))).size(left_font).color(egui::Color32::WHITE))
                                .sense(egui::Sense::drag()))
                            .on_hover_text(self.prefs.language.text("当前录制累计捕获帧数"));
                        if count.drag_started() {
                            self.toolbar_moved = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        let counting = self.countdown_deadline.is_some();
                        let record_icon = if counting { ToolIcon::Cancel } else if self.working {
                            ToolIcon::Stop
                        } else { ToolIcon::Record };
                        let record_color = if self.working || counting {
                            self.prefs.theme.record_color()
                        } else { self.prefs.theme.accent() };
                        if tool_button(ui, record_icon, record_color, !self.stopping)
                            .on_hover_text(if counting { self.prefs.language.text("取消录制倒计时") }
                                else if self.working { self.prefs.language.text("结束录制并保存 MP4") }
                                else { self.prefs.language.text("开始录制") }).clicked() {
                            if counting { self.cancel_countdown(); }
                            else if self.working { self.stop(); }
                            else { self.schedule_start(ctx); }
                        }
                        if tool_button(ui, ToolIcon::ScreenshotFullscreen, self.prefs.theme.accent(), !self.stopping)
                            .on_hover_text(format!("{} (Alt+Shift+A)", self.prefs.language.text("全屏截图"))).clicked() {
                            self.screenshot_begin(ctx, ScreenshotMode::Fullscreen);
                        }
                        if tool_button(ui, ToolIcon::ScreenshotRegion, self.prefs.theme.accent(), !self.stopping)
                            .on_hover_text(format!("{} ({})", self.prefs.language.text("区域截图"), self.shortcuts.region.label())).clicked() {
                            self.screenshot_begin(ctx, ScreenshotMode::Region);
                        }
                        if tool_button(ui, ToolIcon::Settings, self.prefs.theme.accent(), true)
                            .on_hover_text(self.prefs.language.text("打开录制设置")).clicked() {
                            self.enter_settings(ctx);
                        }
                        if tool_button(ui, ToolIcon::Folder, self.prefs.theme.accent(), true)
                            .on_hover_text(self.prefs.language.text("打开录制文件夹")).clicked() {
                            self.open_output_folder();
                        }
                        if tool_button(ui, ToolIcon::Exit, self.prefs.theme.accent(), true)
                            .on_hover_text(self.prefs.language.text("收起到系统托盘（右键托盘图标退出）")).clicked() {
                            self.minimize_to_tray(ctx);
                        }
                    });
                });
        }

        fn settings_ui(&mut self, ctx: &egui::Context) {
            let lang = self.prefs.language;
            let old = self.prefs;
            let locked = self.working || self.countdown_deadline.is_some();
            egui::TopBottomPanel::top("settings-title")
                .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 5)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(lang.text("设置"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("ScreenRust  {} 0.16.0", lang.text("版本")));
                        });
                    });
                });
            egui::TopBottomPanel::bottom("settings-actions").show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(lang.text("确定当前为默认设置")).clicked() {
                        self.confirm_settings(ctx);
                    }
                    if ui.button(lang.text("取消")).clicked() {
                        self.cancel_settings(ctx);
                    }
                });
                if let Some(error) = &self.settings_error {
                    ui.colored_label(egui::Color32::RED, error.as_str());
                }
                ui.add_space(6.0);
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("settings-vertical-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 9.0);
                        ui.add_space(8.0);
                        ui.add_enabled_ui(!locked, |ui| {
                            let selected = self.sources.get(self.selection)
                                .map(|source| display_source(&source.label, lang))
                                .unwrap_or_else(|| lang.text("请选择显示器或窗口").to_owned());
                            egui::ComboBox::from_id_salt("capture-source")
                                .selected_text(selected).width(ui.available_width().min(510.0))
                                .show_ui(ui, |ui| {
                                    for (index, source) in self.sources.iter().enumerate() {
                                        ui.selectable_value(&mut self.selection, index,
                                            display_source(&source.label, lang));
                                    }
                                });
                        });
                        thin_separator(ui);
                        if ui.add_enabled(!locked,
                            egui::Button::new(lang.text("刷新显示器/窗口列表"))).clicked() {
                            let previous = self.captured_settings().target_key;
                            self.sources = available_sources();
                            self.selection = if previous.is_empty() { 0 }
                                else { self.sources.iter().position(|source| source.key == previous)
                                    .unwrap_or(self.sources.len()) };
                        }
                        thin_separator(ui);
                        ui.add_enabled(!locked, egui::Checkbox::new(&mut self.cursor,
                            lang.text("在视频中显示鼠标指针")));
                        thin_separator(ui);
                        ui.add_enabled_ui(!locked, |ui| {
                            egui::ComboBox::from_id_salt("codec")
                                .selected_text(lang.text(self.codec.label()))
                                .width(ui.available_width().min(510.0))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.codec, Codec::H264,
                                        lang.text(Codec::H264.label()));
                                    ui.selectable_value(&mut self.codec, Codec::Hevc,
                                        lang.text(Codec::Hevc.label()));
                                });
                        });
                        thin_separator(ui);
                        ui.add_enabled(!locked, egui::Slider::new(&mut self.frame_rate, 15..=60)
                            .text(lang.text("目标帧率 FPS")));
                        thin_separator(ui);
                        ui.add_enabled(!locked, egui::Slider::new(&mut self.bitrate_mbps, 2..=50)
                            .text(lang.text("视频码率 Mbps")));
                        thin_separator(ui);
                        ui.add_enabled_ui(!locked, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(lang.text("录制前倒计时"));
                                egui::ComboBox::from_id_salt("countdown-seconds")
                                    .selected_text(if self.prefs.countdown_seconds == 0 {
                                        lang.text("立即开始").to_owned()
                                    } else { format!("{} {}", self.prefs.countdown_seconds, lang.text("秒")) })
                                    .show_ui(ui, |ui| {
                                        for seconds in COUNTDOWN_CHOICES {
                                            ui.selectable_value(&mut self.prefs.countdown_seconds, seconds,
                                                if seconds == 0 { lang.text("立即开始").to_owned() }
                                                else { format!("{seconds} {}", lang.text("秒")) });
                                        }
                                    });
                            });
                        });
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("主题"));
                            egui::ComboBox::from_id_salt("theme")
                                .selected_text(lang.text(self.prefs.theme.label()))
                                .show_ui(ui, |ui| {
                                    for theme in Theme::ALL {
                                        ui.selectable_value(&mut self.prefs.theme, theme,
                                            lang.text(theme.label()));
                                    }
                                });
                        });
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("界面语言"));
                            egui::ComboBox::from_id_salt("interface-language")
                                .selected_text(self.prefs.language.label())
                                .show_ui(ui, |ui| {
                                    for language in Language::ALL {
                                        ui.selectable_value(&mut self.prefs.language, language,
                                            language.label());
                                    }
                                });
                        });
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("字体"));
                            let response = egui::ComboBox::from_id_salt("font")
                                .selected_text(lang.text(self.prefs.font.label()))
                                .show_ui(ui, |ui| {
                                    for font in ChineseFont::ALL {
                                        ui.selectable_value(&mut self.prefs.font, font,
                                            lang.text(font.label()));
                                    }
                                });
                            response.response.on_hover_text(format!("{}: {}",
                                lang.text("实际字体"), self.actual_font));
                        });
                        thin_separator(ui);
                        ui.add(egui::Slider::new(&mut self.prefs.font_size, 12.0..=22.0)
                            .step_by(1.0).text(lang.text("界面字号")));
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("停止录屏快捷键"));
                            egui::ComboBox::from_id_salt("key-stop")
                                .selected_text(self.shortcuts.stop.label()).show_ui(ui, |ui| {
                                    for key in StopKey::ALL {
                                        ui.selectable_value(&mut self.shortcuts.stop, key, key.label());
                                    }
                                });
                        });
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("区域截图快捷键"));
                            egui::ComboBox::from_id_salt("key-region")
                                .selected_text(self.shortcuts.region.label()).show_ui(ui, |ui| {
                                    for key in RegionKey::ALL {
                                        ui.selectable_value(&mut self.shortcuts.region, key, key.label());
                                    }
                                });
                        });
                        thin_separator(ui);
                        ui.horizontal(|ui| {
                            ui.label(lang.text("开始录屏快捷键"));
                            egui::ComboBox::from_id_salt("key-record")
                                .selected_text(self.shortcuts.record.label()).show_ui(ui, |ui| {
                                    for key in RecordKey::ALL {
                                        ui.selectable_value(&mut self.shortcuts.record, key, key.label());
                                    }
                                });
                        });
                        thin_separator(ui);
                        if directory_path_row(ui, lang.text("视频目录路径"),
                            &mut self.directory, !locked, lang.text("打开文件夹")) {
                            self.open_output_folder();
                        }
                        thin_separator(ui);
                        if directory_path_row(ui, lang.text("截图目录路径"),
                            &mut self.screenshot_directory, true, lang.text("打开文件夹")) {
                            self.open_screenshot_folder();
                        }
                        ui.add_space(10.0);
                    });
            });
            if self.prefs != old { self.set_preference(ctx, old); }
        }

    }

    fn directory_path_row(ui: &mut egui::Ui, label: &str, path: &mut String,
        editable: bool, open_label: &str) -> bool {
        let mut open = false;
        ui.horizontal(|ui| {
            ui.label(label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(5.0); // right edge -> 5pt gap -> Open Folder button
                open = ui.button(open_label).clicked();
                let width = ui.available_width().max(20.0);
                ui.add_enabled(editable, egui::TextEdit::singleline(path).desired_width(width));
            });
        });
        open
    }
