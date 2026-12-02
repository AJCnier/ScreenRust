    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum UiMode { Compact, Settings, Screenshot, ScreenshotPending }

    const COMPACT_SIZE: [f32; 2] = [452.0, 54.0];
    const SETTINGS_SIZE: [f32; 2] = [660.0, 470.0];
    const SETTINGS_MAX_SCREEN_FRACTION: f32 = 0.50;
    const SETTINGS_FRAME_ALLOWANCE: f32 = 24.0;

    fn settings_max_inner_width(monitor_width_points: f32) -> f32 {
        (monitor_width_points * SETTINGS_MAX_SCREEN_FRACTION - SETTINGS_FRAME_ALLOWANCE).max(1.0)
    }
    const TOOL_ICON_SIZE: f32 = 40.0;

    #[derive(Clone, Copy)]
    enum ToolIcon { Record, Stop, Cancel, ScreenshotRegion, ScreenshotFullscreen, Settings, Folder, Exit }

    fn tool_button(ui: &mut egui::Ui, icon: ToolIcon, color: egui::Color32, enabled: bool) -> egui::Response {
        let response = ui.add_enabled(enabled,
            egui::Button::new("").fill(color).min_size(egui::vec2(TOOL_ICON_SIZE, TOOL_ICON_SIZE)));
        let c = response.rect.center();
        let white = egui::Color32::WHITE;
        let stroke = egui::Stroke::new(2.4_f32, white);
        let painter = ui.painter();
        match icon {
            ToolIcon::Record => {
                painter.circle_stroke(c, 10.5, stroke);
                painter.circle_filled(c, 5.1, white);
            }
            ToolIcon::Stop => {
                painter.rect_filled(egui::Rect::from_center_size(c, egui::vec2(15.0, 15.0)), 2.0, white);
            }
            ToolIcon::Cancel | ToolIcon::Exit => {
                let r = 8.0;
                painter.line_segment([egui::pos2(c.x-r, c.y-r), egui::pos2(c.x+r, c.y+r)], stroke);
                painter.line_segment([egui::pos2(c.x-r, c.y+r), egui::pos2(c.x+r, c.y-r)], stroke);
            }
            ToolIcon::ScreenshotRegion => {
                for (x,y,sx,sy) in [(-11.0,-9.0,1.0,1.0),(11.0,-9.0,-1.0,1.0),
                                     (-11.0,9.0,1.0,-1.0),(11.0,9.0,-1.0,-1.0)] {
                    let p=egui::pos2(c.x+x,c.y+y);
                    painter.line_segment([p,egui::pos2(p.x+sx*6.0,p.y)],stroke);
                    painter.line_segment([p,egui::pos2(p.x,p.y+sy*6.0)],stroke);
                }
            }
            ToolIcon::ScreenshotFullscreen => {
                painter.rect_stroke(egui::Rect::from_center_size(egui::pos2(c.x,c.y-3.0),
                    egui::vec2(23.0,16.0)),2.0,stroke,egui::StrokeKind::Middle);
                painter.line_segment([egui::pos2(c.x,c.y+5.0),egui::pos2(c.x,c.y+10.0)],stroke);
                painter.line_segment([egui::pos2(c.x-7.0,c.y+10.0),egui::pos2(c.x+7.0,c.y+10.0)],stroke);
            }
            ToolIcon::Settings => {
                painter.circle_stroke(c, 7.0, stroke);
                painter.circle_filled(c, 2.5, white);
                for i in 0..8 {
                    let angle = i as f32 * std::f32::consts::TAU / 8.0;
                    let a = egui::pos2(c.x+9.0*angle.cos(), c.y+9.0*angle.sin());
                    let b = egui::pos2(c.x+12.0*angle.cos(), c.y+12.0*angle.sin());
                    painter.line_segment([a, b], stroke);
                }
            }
            ToolIcon::Folder => {
                let p = |dx: f32, dy: f32| egui::pos2(c.x+dx, c.y+dy);
                for (a,b) in [
                    (p(-11.0,-7.0),p(-3.0,-7.0)),
                    (p(-3.0,-7.0),p(0.0,-3.0)),
                    (p(0.0,-3.0),p(11.0,-3.0)),
                    (p(11.0,-3.0),p(11.0,8.0)),
                    (p(11.0,8.0),p(-11.0,8.0)),
                    (p(-11.0,8.0),p(-11.0,-7.0)),
                ] { painter.line_segment([a,b], stroke); }
            }
        }
        response
    }

