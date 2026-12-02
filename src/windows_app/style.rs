    fn locate_font(requested: ChineseFont) -> Option<(Vec<u8>, String)> {
        let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let fonts = windir.join("Fonts");
        let mut visited = [false; 3];
        for choice in [requested, ChineseFont::Yahei, ChineseFont::Dengxian, ChineseFont::SourceHan] {
            let index = match choice { ChineseFont::Yahei => 0, ChineseFont::Dengxian => 1, ChineseFont::SourceHan => 2 };
            if visited[index] { continue; }
            visited[index] = true;
            for file in choice.filenames() {
                if let Ok(bytes) = std::fs::read(fonts.join(file)) {
                    return Some((bytes, choice.label().to_owned()));
                }
            }
        }
        for file in ["simhei.ttf", "simsun.ttc", "msjh.ttc"] {
            if let Ok(bytes) = std::fs::read(fonts.join(file)) {
                return Some((bytes, format!("系统字体（{file}）")));
            }
        }
        None
    }
    fn setup_font(ctx: &egui::Context, chosen: ChineseFont) -> String {
        if let Some((bytes, actual)) = locate_font(chosen) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert("screenrust_zh".to_owned(), egui::FontData::from_owned(bytes).into());
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().insert(0, "screenrust_zh".to_owned());
            }
            ctx.set_fonts(fonts);
            actual
        } else {
            ctx.set_fonts(egui::FontDefinitions::default());
            "未找到可用中文系统字体（可能显示方框）".to_owned()
        }
    }
    fn apply_style(ctx: &egui::Context, theme: Theme, font_size: f32) {
        let mut style = (*ctx.style()).clone();
        style.visuals = theme.visuals();
        style.spacing.item_spacing = egui::vec2(9.0, 9.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(font_size + 7.0));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(font_size));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(font_size));
        style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional((font_size - 2.0).max(11.0)));
        style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(font_size));
        ctx.set_style(style);
    }

    fn thin_separator(ui: &mut egui::Ui) {
        let width = ui.available_width().max(1.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
        let color = ui.visuals().widgets.noninteractive.fg_stroke.color.linear_multiply(0.40);
        ui.painter().line_segment(
            [egui::pos2(rect.left(), rect.center().y),
             egui::pos2(rect.right(), rect.center().y)],
            egui::Stroke::new(0.5_f32, color),
        );
    }

