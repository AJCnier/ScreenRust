    #[cfg(test)]
    mod tests {
        #[test]
        fn tray_actions_are_separate_from_toolbar_hiding() {
            use super::tray_port::Action;
            assert_ne!(Action::Show, Action::Quit);
            assert_ne!(Action::Settings, Action::Folder);
            assert_eq!(COMPACT_SIZE[1], 54.0);
        }
        use super::*;

        #[test]
        fn compact_mode_is_distinct_from_settings_mode() {
            assert_ne!(UiMode::Compact, UiMode::Settings);
            assert_ne!(UiMode::Compact, UiMode::Screenshot);
            assert!(COMPACT_SIZE[0] < SETTINGS_SIZE[0]);
        }

        #[test]
        fn control_bar_is_one_icon_row_only() {
            assert!(COMPACT_SIZE[1] >= TOOL_ICON_SIZE);
            assert!(COMPACT_SIZE[1] <= TOOL_ICON_SIZE + 14.0);
            assert_eq!(COMPACT_SIZE, [452.0,54.0]);
        }

        #[test]
        fn screenshot_coordinates_map_from_viewport_to_image() {
            let r=egui::Rect::from_min_size(egui::pos2(0.0,0.0),egui::vec2(500.0,250.0));
            assert_eq!(screenshot_crop(r,egui::pos2(100.0,50.0),egui::pos2(200.0,100.0),1000,500),Some((200,100,200,100)));
            assert_eq!(screenshot_crop(r,egui::pos2(100.0,50.0),egui::pos2(100.0,50.0),1000,500),None);
        }

        #[test]
        fn region_crop_contains_only_selected_pixels() {
            let mut rgba = Vec::new();
            for y in 0..3u32 {
                for x in 0..4u32 { rgba.extend_from_slice(&[x as u8, y as u8, 99, 255]); }
            }
            let frame = ShotPixels { width: 4, height: 3, rgba };
            let cropped = crop_image(&frame, (1, 1, 2, 2)).unwrap();
            assert_eq!((cropped.width,cropped.height), (2,2));
            assert_eq!(cropped.rgba.len(),16);
            assert_eq!(&cropped.rgba[0..4], &[1,1,99,255]);
            assert_eq!(&cropped.rgba[12..16], &[2,2,99,255]);
            assert_eq!(frame.rgba.len(),48); // original screen unchanged
        }

        #[test]
        fn invalid_region_rejected_with_no_fullscreen_fallback() {
            let frame = ShotPixels { width: 2, height: 2, rgba: vec![255;16] };
            assert!(crop_image(&frame, (1,1,2,2)).is_err());
            assert!(crop_image(&frame, (0,0,0,2)).is_err());
            assert!(crop_image(&frame, (u32::MAX,0,1,1)).is_err());
        }

        #[test]
        fn shortcut_defaults_and_roundtrip() {
            let s = ShortcutSettings::default();
            assert_eq!(s.stop.label(), "ESC");
            assert_eq!(s.region.label(), "Alt+A");
            assert_eq!(s.record.label(), "Alt+Z");
            for value in StopKey::ALL { assert_eq!(StopKey::from_key(value.key()), value); }
            for value in RegionKey::ALL { assert_eq!(RegionKey::from_key(value.key()), value); }
            for value in RecordKey::ALL { assert_eq!(RecordKey::from_key(value.key()), value); }
            assert_eq!(StopKey::from_key("invalid"), StopKey::Escape);
        }
        #[test]
        fn screenshot_directory_can_contain_chinese_and_equals() {
            let s = r"C:\Users\测试\Pictures=截图";
            assert_eq!(hex_decode(&hex_encode(s)).as_deref(), Some(s));
        }
        #[test]
        fn screenshot_modes_produce_distinct_filenames() {
            assert_eq!(ScreenshotMode::Region.file_part(),"Region");
            assert_eq!(ScreenshotMode::Fullscreen.file_part(),"Fullscreen");
            assert_ne!(ScreenshotMode::Region.file_part(),ScreenshotMode::Fullscreen.file_part());
        }

        #[test]
        fn save_and_restore_works_for_chinese_paths_and_window_keys() {
            let sample = "C:\\Users\\王明\\Videos=录制\n测试";
            assert_eq!(hex_decode(&hex_encode(sample)).as_deref(), Some(sample));
            let window = "window|我的窗口=演示";
            assert_eq!(hex_decode(&hex_encode(window)).as_deref(), Some(window));
            assert!(hex_decode("broken value").is_none());
        }

        #[test]
        fn new_defaults_include_video_settings() {
            let s = SavedSettings::default();
            assert_eq!(s.frame_rate, 30);
            assert_eq!(s.bitrate_mbps, 8);
            assert_eq!(s.codec, Codec::H264);
            assert!(s.cursor);
            assert_eq!(s.screenshot_directory, default_screenshot_dir());
            assert_eq!(s.shortcuts, ShortcutSettings::default());
        }

        #[test]
        fn languages_have_stable_persistence_keys_and_recover() {
            for l in Language::ALL {
                assert_eq!(Language::from_key(l.key()), l);
                assert!(!l.label().is_empty());
                assert!(!l.text("界面字号").is_empty());
                assert!(!l.text("确定当前为默认设置").is_empty());
                assert!(!l.text("字体").is_empty());
                assert!(!l.text("截图目录路径").is_empty());
                assert!(!l.text("停止录屏快捷键").is_empty());
            }
            assert_eq!(Language::from_key("old-unknown"), Language::Chinese);
        }
        #[test]
        fn font_size_default_is_sixteen_and_persistable() {
            let prefs = Preferences::default();
            assert_eq!(prefs.font_size,16.0);
            assert_eq!(prefs.language, Language::Chinese);
            let saved = SavedSettings::default();
            assert_eq!(saved.prefs.font_size,16.0);
        }
        #[test]
        fn toolbar_and_settings_maintain_distinct_drafts() {
            let original = SavedSettings::default();
            let mut draft = original.clone();
            draft.prefs.font_size = 19.0;
            draft.prefs.language = Language::Spanish;
            draft.screenshot_directory = r"D:\截图".into();
            draft.shortcuts.record = RecordKey::CtrlAltR;
            draft.toolbar_position = Some((440.0,220.0));
            assert_ne!(draft,original);
            assert_eq!(original.prefs.font_size,16.0);
            assert_eq!(original.prefs.language,Language::Chinese);
            assert!(original.toolbar_position.is_none());
            assert_ne!(draft.screenshot_directory,original.screenshot_directory);
            assert_ne!(draft.shortcuts,original.shortcuts);
        }

        #[test]
        fn startup_defaults_remain_backwards_compatible() {
            let options = SavedSettings::default();
            assert_eq!(options.frame_rate, 30);
            assert_eq!(options.bitrate_mbps, 8);
            assert_eq!(options.prefs.font_size, 16.0);
            assert_eq!(options.shortcuts.record, RecordKey::AltZ);
            assert_eq!(options.shortcuts.stop, StopKey::Escape);
        }
        #[test]
        fn screenshot_bounds_are_checked_before_memory_copy() {
            let image = ShotPixels { width: 1, height: 1, rgba: vec![1, 2, 3, 4] };
            assert!(crop_image(&image, (0,0,u32::MAX,1)).is_err());
            assert!(crop_image(&image, (0,0,1,0)).is_err());
        }
        #[test]
        fn countdown_default_is_three_seconds() {
            assert_eq!(Preferences::default().countdown_seconds, 3);
            assert_eq!(COUNTDOWN_CHOICES, [0, 3, 5, 10]);
        }

        #[test]
        fn countdown_ceil_and_zero_at_deadline() {
            let now = Instant::now();
            let deadline = now + Duration::from_secs(3);
            assert_eq!(countdown_remaining(deadline, now), 3);
            assert_eq!(countdown_remaining(deadline, now + Duration::from_millis(100)), 3);
            assert_eq!(countdown_remaining(deadline, now + Duration::from_secs(1)), 2);
            assert_eq!(countdown_remaining(deadline, now + Duration::from_secs(2)), 1);
            assert_eq!(countdown_remaining(deadline, deadline), 0);
            assert_eq!(countdown_remaining(deadline, deadline + Duration::from_secs(2)), 0);
        }

        #[test]
        fn settings_width_limit_never_exceeds_half_the_monitor() {
            for monitor_width in [800.0_f32, 1024.0, 1280.0, 1920.0, 3840.0] {
                let cap = settings_max_inner_width(monitor_width);
                assert!(cap + SETTINGS_FRAME_ALLOWANCE <= monitor_width * 0.50 + 0.001);
                assert!(SETTINGS_SIZE[0].min(cap) <= monitor_width * 0.50);
            }
            assert_eq!(settings_max_inner_width(1280.0), 616.0);
        }
    }
