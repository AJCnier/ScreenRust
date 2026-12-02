    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ScreenshotMode { Region, Fullscreen }
    impl ScreenshotMode {
        fn file_part(self) -> &'static str {
            match self { Self::Region => "Region", Self::Fullscreen => "Fullscreen" }
        }
    }
