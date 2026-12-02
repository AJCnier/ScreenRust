    type CaptureError = Box<dyn std::error::Error + Send + Sync>;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Codec {
        H264,
        Hevc,
    }

    impl Codec {
        fn label(self) -> &'static str {
            match self {
                Self::H264 => "H.264（兼容优先）",
                Self::Hevc => "H.265 / HEVC（需硬件支持）",
            }
        }
        fn subtype(self) -> VideoSettingsSubType {
            match self {
                Self::H264 => VideoSettingsSubType::H264,
                Self::Hevc => VideoSettingsSubType::HEVC,
            }
        }
    }

    #[derive(Clone, Copy)]
    enum CaptureTarget {
        Monitor(Monitor),
        Window(Window),
    }

    struct Source {
        label: String,
        key: String,
        target: CaptureTarget,
    }

    #[derive(Clone)]
    struct Config {
        output: PathBuf,
        frame_rate: u32,
        bitrate_mbps: u32,
        codec: Codec,
        cursor: bool,
        frames: Arc<AtomicU64>,
    }

    struct Recorder {
        encoder: Option<VideoEncoder>,
        config: Config,
    }

    impl Recorder {
        fn finalize(&mut self) -> Result<(), CaptureError> {
            if let Some(encoder) = self.encoder.take() {
                encoder.finish()?;
            }
            Ok(())
        }
    }

    impl GraphicsCaptureApiHandler for Recorder {
        type Flags = Config;
        type Error = CaptureError;

        fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
            Ok(Self { encoder: None, config: ctx.flags })
        }

        fn on_frame_arrived(
            &mut self,
            frame: &mut Frame,
            _control: InternalCaptureControl,
        ) -> Result<(), Self::Error> {
            if self.encoder.is_none() {
                let (width, height) = (frame.width(), frame.height());
                if width == 0 || height == 0 {
                    return Err("捕获到空画面".into());
                }
                let video = VideoSettingsBuilder::new(width, height)
                    .sub_type(self.config.codec.subtype())
                    .frame_rate(self.config.frame_rate)
                    .bitrate(self.config.bitrate_mbps * 1_000_000);
                self.encoder = Some(VideoEncoder::new(
                    video,
                    AudioSettingsBuilder::default().disabled(true),
                    ContainerSettingsBuilder::default(),
                    &self.config.output,
                )?);
            }
            if let Some(encoder) = self.encoder.as_mut() {
                encoder.send_frame(frame)?;
                self.config.frames.fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        }

        fn on_closed(&mut self) -> Result<(), Self::Error> {
            self.finalize()
        }
    }

    enum Command { Stop }
    enum Event {
        Started(PathBuf),
        Finished(Result<PathBuf, String>),
        ScreenshotReady(ScreenshotMode, Result<ShotPixels, String>),
    }

    fn output_path(directory: &Path) -> Result<PathBuf, String> {
        std::fs::create_dir_all(directory).map_err(|e| format!("无法创建录制文件夹：{e}"))?;
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();
        for n in 0..1000 {
            let path = directory.join(format!("ScreenRust_{seconds}_{n:03}.mp4"));
            if !path.exists() { return Ok(path); }
        }
        Err("无法生成唯一的视频文件名".into())
    }

    fn run_recording(
        target: CaptureTarget,
        config: Config,
        commands: mpsc::Receiver<Command>,
        events: mpsc::Sender<Event>,
        repaint: egui::Context,
    ) {
        let result = (|| -> Result<PathBuf, String> {
            let file = config.output.clone();
            let cursor = if config.cursor {
                CursorCaptureSettings::WithCursor
            } else {
                CursorCaptureSettings::WithoutCursor
            };
            let interval = MinimumUpdateIntervalSettings::Default;
            let control = match target {
                CaptureTarget::Monitor(m) => Recorder::start_free_threaded(Settings::new(
                    m, cursor, DrawBorderSettings::Default,
                    SecondaryWindowSettings::Default, interval,
                    DirtyRegionSettings::Default, ColorFormat::Rgba8, config,
                )),
                CaptureTarget::Window(w) => Recorder::start_free_threaded(Settings::new(
                    w, cursor, DrawBorderSettings::Default,
                    SecondaryWindowSettings::Default, interval,
                    DirtyRegionSettings::Default, ColorFormat::Rgba8, config,
                )),
            }
            .map_err(|e| format!("启动录制失败：{e}"))?;

            let callback = control.callback();
            let _ = events.send(Event::Started(file.clone()));
            repaint.request_repaint();
            loop {
                if control.is_finished() { break; }
                match commands.recv_timeout(Duration::from_millis(100)) {
                    Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
            let capture_result = if control.is_finished() { control.wait() } else { control.stop() };
            let finalize_result = callback.lock().finalize();
            capture_result.map_err(|e| format!("录制过程失败：{e}"))?;
            finalize_result.map_err(|e| format!("保存 MP4 失败：{e}"))?;
            if !file.exists() {
                return Err("未捕获画面，未生成 MP4 文件".into());
            }
            let size = std::fs::metadata(&file).map_err(|e| e.to_string())?.len();
            if size == 0 { return Err("MP4 文件为空".into()); }
            Ok(file)
        })();
        let _ = events.send(Event::Finished(result));
        repaint.request_repaint();
    }

    fn available_sources() -> Vec<Source> {
        let mut sources = Vec::new();
        if let Ok(monitors) = Monitor::enumerate() {
            for (i, m) in monitors.into_iter().enumerate() {
                let name = m.name().unwrap_or_else(|_| format!("Monitor {}", i + 1));
                let w = m.width().unwrap_or(0);
                let h = m.height().unwrap_or(0);
                sources.push(Source {
                    label: format!("显示器 {} | {} | {}×{}", i + 1, name, w, h),
                    key: format!("monitor|{i}|{name}"),
                    target: CaptureTarget::Monitor(m),
                });
            }
        }
        if let Ok(windows) = Window::enumerate() {
            for w in windows {
                let title = w.title().unwrap_or_default();
                if !title.trim().is_empty() {
                    sources.push(Source {
                        label: format!("窗口 | {}", title),
                        key: format!("window|{title}"),
                        target: CaptureTarget::Window(w),
                    });
                }
            }
        }
        sources
    }

