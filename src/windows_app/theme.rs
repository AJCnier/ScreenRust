    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Theme {
        Dark,
        Light,
        Business,
        Soft,
    }

    impl Theme {
        const ALL: [Theme; 4] = [Theme::Dark, Theme::Light, Theme::Business, Theme::Soft];

        fn key(self) -> &'static str {
            match self {
                Self::Dark => "dark",
                Self::Light => "light",
                Self::Business => "business",
                Self::Soft => "soft",
            }
        }
        fn from_key(value: &str) -> Self {
            match value {
                "light" => Self::Light,
                "business" => Self::Business,
                "soft" => Self::Soft,
                _ => Self::Dark,
            }
        }
        fn label(self) -> &'static str {
            match self {
                Self::Dark => "深色专业",
                Self::Light => "浅色清新",
                Self::Business => "蓝灰商务",
                Self::Soft => "护眼柔和",
            }
        }
        fn colors(self) -> (egui::Color32, egui::Color32, egui::Color32, egui::Color32) {
            use egui::Color32 as C;
            match self {
                Self::Dark => (C::from_rgb(15, 23, 42), C::from_rgb(30, 41, 59), C::from_rgb(59, 130, 246), C::from_rgb(239, 68, 68)),
                Self::Light => (C::from_rgb(248, 250, 252), C::WHITE, C::from_rgb(59, 130, 246), C::from_rgb(244, 63, 94)),
                Self::Business => (C::from_rgb(229, 234, 243), C::from_rgb(212, 221, 235), C::from_rgb(79, 110, 247), C::from_rgb(255, 92, 92)),
                Self::Soft => (C::from_rgb(240, 247, 240), C::from_rgb(230, 242, 230), C::from_rgb(34, 157, 84), C::from_rgb(248, 113, 113)),
            }
        }
        fn accent(self) -> egui::Color32 { self.colors().2 }
        fn record_color(self) -> egui::Color32 { self.colors().3 }
        fn visuals(self) -> egui::Visuals {
            use egui::Color32 as C;
            let dark = self == Self::Dark;
            let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            let (bg, panel, accent, _) = self.colors();
            let text = if dark { C::from_rgb(237, 242, 248) } else { C::from_rgb(22, 36, 58) };
            let hover = if dark { C::from_rgb(51, 65, 85) } else { C::from_rgb(197, 212, 231) };
            v.panel_fill = bg;
            v.window_fill = panel;
            v.faint_bg_color = panel;
            v.extreme_bg_color = bg;
            v.override_text_color = Some(text);
            v.widgets.noninteractive.bg_fill = panel;
            v.widgets.inactive.bg_fill = panel;
            v.widgets.hovered.bg_fill = hover;
            v.widgets.active.bg_fill = accent;
            v.widgets.open.bg_fill = hover;
            v.selection.bg_fill = accent;
            v.selection.stroke = egui::Stroke::new(1.0_f32, C::WHITE);
            v.hyperlink_color = accent;
            v
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ChineseFont { Yahei, Dengxian, SourceHan }
    impl ChineseFont {
        const ALL: [Self; 3] = [Self::Yahei, Self::Dengxian, Self::SourceHan];
        fn key(self) -> &'static str {
            match self { Self::Yahei => "yahei", Self::Dengxian => "dengxian", Self::SourceHan => "sourcehan" }
        }
        fn from_key(s: &str) -> Self {
            match s { "dengxian" => Self::Dengxian, "sourcehan" => Self::SourceHan, _ => Self::Yahei }
        }
        fn label(self) -> &'static str {
            match self { Self::Yahei => "微软雅黑", Self::Dengxian => "等线", Self::SourceHan => "思源黑体" }
        }
        fn filenames(self) -> &'static [&'static str] {
            match self {
                Self::Yahei => &["msyh.ttc", "msyh.ttf", "msyhl.ttc"],
                Self::Dengxian => &["Deng.ttf", "deng.ttf", "Dengb.ttf"],
                Self::SourceHan => &["SourceHanSansSC-Regular.otf", "SourceHanSansCN-Regular.otf", "NotoSansSC-Regular.ttf", "NotoSansCJKsc-Regular.otf"],
            }
        }
    }
