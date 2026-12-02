    const COUNTDOWN_CHOICES: [u32; 4] = [0, 3, 5, 10];

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Preferences {
        theme: Theme,
        font: ChineseFont,
        font_size: f32,
        countdown_seconds: u32,
        language: Language,
    }
    impl Default for Preferences {
        fn default() -> Self {
            Self { theme: Theme::Dark, font: ChineseFont::Yahei, font_size: 16.0, countdown_seconds: 3, language: Language::Chinese }
        }
    }

    fn countdown_remaining(deadline: Instant, now: Instant) -> u32 {
        let remaining_ms = deadline.saturating_duration_since(now).as_millis();
        ((remaining_ms + 999) / 1000).min(u32::MAX as u128) as u32
    }
    fn preference_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")));
        base.join("ScreenRust").join("ui_settings.ini")
    }
    #[derive(Clone, Debug, PartialEq)]
    struct SavedSettings {
        prefs: Preferences,
        target_key: String,
        directory: String,
        screenshot_directory: String,
        shortcuts: ShortcutSettings,
        frame_rate: u32,
        bitrate_mbps: u32,
        codec: Codec,
        cursor: bool,
        toolbar_position: Option<(f32, f32)>,
    }
    impl Default for SavedSettings {
        fn default() -> Self {
            Self {
                prefs: Preferences::default(),
                target_key: String::new(),
                directory: default_output_dir(),
                screenshot_directory: default_screenshot_dir(),
                shortcuts: ShortcutSettings::default(),
                frame_rate: 30,
                bitrate_mbps: 8,
                codec: Codec::H264,
                cursor: true,
                toolbar_position: None,
            }
        }
    }

    fn hex_encode(value: &str) -> String {
        let mut result = String::with_capacity(value.len() * 2);
        for byte in value.bytes() {
            use std::fmt::Write;
            let _ = write!(&mut result, "{byte:02x}");
        }
        result
    }
    fn hex_decode(value: &str) -> Option<String> {
        if value.len() % 2 != 0 { return None; }
        let bytes: Option<Vec<u8>> = value.as_bytes().chunks_exact(2).map(|pair| {
            let hex = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(hex, 16).ok()
        }).collect();
        String::from_utf8(bytes?).ok()
    }
    fn load_saved_settings() -> SavedSettings {
        let mut saved = SavedSettings::default();
        if let Ok(contents) = std::fs::read_to_string(preference_path()) {
            for line in contents.lines() {
                if let Some((k, val)) = line.trim().split_once('=') {
                    let val = val.trim();
                    match k.trim() {
                        "theme" => saved.prefs.theme = Theme::from_key(val),
                        "font" => saved.prefs.font = ChineseFont::from_key(val),
                        "language" => saved.prefs.language = Language::from_key(val),
                        "font_size" => if let Ok(size) = val.parse::<f32>() {
                            if size.is_finite() { saved.prefs.font_size = size.clamp(12.0, 22.0); }
                        },
                        "countdown_seconds" => if let Ok(seconds) = val.parse::<u32>() {
                            if COUNTDOWN_CHOICES.contains(&seconds) { saved.prefs.countdown_seconds = seconds; }
                        },
                        "source_key_hex" => if let Some(key) = hex_decode(val) { saved.target_key = key; },
                        "output_dir_hex" => if let Some(dir) = hex_decode(val) {
                            if !dir.trim().is_empty() { saved.directory = dir; }
                        },
                        "screenshot_dir_hex" => if let Some(dir) = hex_decode(val) {
                            if !dir.trim().is_empty() { saved.screenshot_directory = dir; }
                        },
                        "shortcut_stop" => saved.shortcuts.stop = StopKey::from_key(val),
                        "shortcut_region" => saved.shortcuts.region = RegionKey::from_key(val),
                        "shortcut_record" => saved.shortcuts.record = RecordKey::from_key(val),
                        "frame_rate" => if let Ok(n) = val.parse::<u32>() {
                            if (15..=60).contains(&n) { saved.frame_rate = n; }
                        },
                        "bitrate_mbps" => if let Ok(n) = val.parse::<u32>() {
                            if (2..=50).contains(&n) { saved.bitrate_mbps = n; }
                        },
                        "codec" => saved.codec = if val == "hevc" { Codec::Hevc } else { Codec::H264 },
                        "cursor" => saved.cursor = matches!(val, "1" | "true"),
                        "toolbar_x" => if let Ok(x) = val.parse::<f32>() {
                            if x.is_finite() && x.abs() < 100000.0 {
                                let y = saved.toolbar_position.map(|(_,y)| y).unwrap_or(0.0);
                                saved.toolbar_position = Some((x,y));
                            }
                        },
                        "toolbar_y" => if let Ok(y) = val.parse::<f32>() {
                            if y.is_finite() && y.abs() < 100000.0 {
                                let x = saved.toolbar_position.map(|(x,_)| x).unwrap_or(0.0);
                                saved.toolbar_position = Some((x,y));
                            }
                        },
                        _ => {}
                    }
                }
            }
        }
        saved
    }
    fn save_saved_settings(saved: &SavedSettings) -> Result<(), String> {
        let file = preference_path();
        let parent = file.parent().ok_or("无法确定配置文件夹")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let content = format!(
            "theme={}\nfont={}\nfont_size={}\ncountdown_seconds={}\nlanguage={}\nsource_key_hex={}\noutput_dir_hex={}\nscreenshot_dir_hex={}\nshortcut_stop={}\nshortcut_region={}\nshortcut_record={}\nframe_rate={}\nbitrate_mbps={}\ncodec={}\ncursor={}\n",
            saved.prefs.theme.key(), saved.prefs.font.key(), saved.prefs.font_size,
            saved.prefs.countdown_seconds, saved.prefs.language.key(), hex_encode(&saved.target_key),
            hex_encode(&saved.directory), hex_encode(&saved.screenshot_directory),
            saved.shortcuts.stop.key(), saved.shortcuts.region.key(), saved.shortcuts.record.key(),
            saved.frame_rate, saved.bitrate_mbps,
            if saved.codec == Codec::Hevc { "hevc" } else { "h264" },
            if saved.cursor { "1" } else { "0" },
        );
        let content = if let Some((x,y)) = saved.toolbar_position {
            format!("{content}toolbar_x={x}\ntoolbar_y={y}\n")
        } else { content };
        let temporary = file.with_extension("ini.tmp");
        use std::io::Write;
        let mut handle = std::fs::File::create(&temporary).map_err(|e| e.to_string())?;
        handle.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
        handle.sync_all().map_err(|e| e.to_string())?;
        drop(handle);
        win_keys::replace_settings_file(&temporary, &file)
            .map_err(|e| format!("替换配置文件失败：{e}（旧配置保留；新内容位于 {}）",temporary.display()))?;
        Ok(())
    }

