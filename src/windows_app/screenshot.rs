    struct ShotPixels { width: u32, height: u32, rgba: Vec<u8> }
    fn take_primary_screenshot() -> Result<ShotPixels, String> {
        let monitors = xcap::Monitor::all().map_err(|e| format!("读取显示器失败：{e}"))?;
        let chosen = monitors.iter().find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| monitors.first()).ok_or("没有检测到显示器")?;
        let image = chosen.capture_image().map_err(|e| format!("截图失败：{e}"))?;
        let (width, height) = image.dimensions();
        Ok(ShotPixels { width, height, rgba: image.into_raw() })
    }
    fn validate_image(image: &ShotPixels) -> Result<(), String> {
        let len = (image.width as usize).checked_mul(image.height as usize)
            .and_then(|n| n.checked_mul(4)).ok_or("截图尺寸溢出")?;
        if image.width == 0 || image.height == 0 || image.rgba.len() != len {
            return Err("截图像素数据长度与分辨率不一致".into());
        }
        Ok(())
    }
    fn save_screenshot(image: &ShotPixels, mode: ScreenshotMode, directory: &Path) -> Result<PathBuf, String> {
        validate_image(image)?;
        std::fs::create_dir_all(directory).map_err(|e| format!("创建截图目录失败：{e}"))?;
        let stamp = win_keys::screenshot_timestamp();
        for n in 0..1000 {
            let filename = directory.join(format!(
                "Screenshot_{}_{}_{n:03}.png", mode.file_part(), stamp));
            let file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&filename) {
                Ok(file) => file,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(format!("创建 PNG 文件失败：{err}")),
            };
            let result = (|| -> Result<(), String> {
                let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
                writer.write_image_data(&image.rgba).map_err(|e| e.to_string())?;
                Ok(())
            })();
            if let Err(error) = result {
                let _ = std::fs::remove_file(&filename);
                return Err(format!("保存 PNG 失败：{error}"));
            }
            return Ok(filename);
        }
        Err("无法生成唯一的截图 PNG 文件名".into())
    }
    fn crop_image(image: &ShotPixels, area: (u32,u32,u32,u32)) -> Result<ShotPixels, String> {
        validate_image(image)?;
        let (left, top, width, height) = area;
        let end_x = left.checked_add(width).ok_or("选区坐标溢出")?;
        let end_y = top.checked_add(height).ok_or("选区坐标溢出")?;
        if width == 0 || height == 0 || end_x > image.width || end_y > image.height {
            return Err("截图选区无效".into());
        }
        let length = (width as usize).checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4)).ok_or("选区尺寸溢出")?;
        let mut rgba = Vec::with_capacity(length);
        for y in top..end_y {
            let offset = (((y as usize) * (image.width as usize)) + (left as usize)) * 4;
            rgba.extend_from_slice(&image.rgba[offset..offset+(width as usize)*4]);
        }
        Ok(ShotPixels { width, height, rgba })
    }
    fn copy_screenshot_to_clipboard(image: &ShotPixels) -> Result<(), String> {
        validate_image(image)?;
        arboard::Clipboard::new().and_then(|mut c| c.set_image(arboard::ImageData {
            width: image.width as usize, height: image.height as usize,
            bytes: Cow::Borrowed(image.rgba.as_slice()),
        })).map_err(|e| format!("复制截图到剪贴板失败：{e}"))
    }
    fn finish_screenshot(image: &ShotPixels, mode: ScreenshotMode, directory: &Path) -> (String, Option<PathBuf>) {
        let clipboard = copy_screenshot_to_clipboard(image);
        let saved = save_screenshot(image, mode, directory);
        match (clipboard, saved) {
            (Ok(()), Ok(path)) => (format!("已复制到剪贴板并保存 PNG：{}", path.display()), Some(path)),
            (Err(e), Ok(path)) => (format!("PNG 已保存：{}；但{e}", path.display()), Some(path)),
            (Ok(()), Err(e)) => (format!("已复制到剪贴板；但{e}"), None),
            (Err(e1), Err(e2)) => (format!("截图输出失败：{e1}；{e2}"), None),
        }
    }
    fn screenshot_crop(rect: egui::Rect, a: egui::Pos2, b: egui::Pos2, w:u32, h:u32) -> Option<(u32,u32,u32,u32)> {
        if rect.width() <= 0.0 || rect.height() <= 0.0 { return None; }
        let xp = |x:f32| (((x-rect.min.x)/rect.width())*w as f32).clamp(0.0,w as f32).round() as u32;
        let yp = |y:f32| (((y-rect.min.y)/rect.height())*h as f32).clamp(0.0,h as f32).round() as u32;
        let (x0,x1) = (xp(a.x).min(xp(b.x)),xp(a.x).max(xp(b.x)));
        let (y0,y1) = (yp(a.y).min(yp(b.y)),yp(a.y).max(yp(b.y)));
        if x1>x0+1 && y1>y0+1 { Some((x0,y0,x1-x0,y1-y0)) } else { None }
    }

