    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum StopKey { Escape, CtrlShiftS }
    impl StopKey {
        const ALL: [Self;2] = [Self::Escape,Self::CtrlShiftS];
        fn key(self) -> &'static str { match self { Self::Escape=>"esc",Self::CtrlShiftS=>"ctrl_shift_s" } }
        fn from_key(s:&str)->Self { match s { "ctrl_shift_s"=>Self::CtrlShiftS,_=>Self::Escape } }
        fn label(self)->&'static str { match self { Self::Escape=>"ESC",Self::CtrlShiftS=>"Ctrl+Shift+S" } }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum RegionKey { AltA, AltQ }
    impl RegionKey {
        const ALL: [Self;2] = [Self::AltA,Self::AltQ];
        fn key(self)->&'static str { match self { Self::AltA=>"alt_a",Self::AltQ=>"alt_q" } }
        fn from_key(s:&str)->Self { match s { "alt_q"=>Self::AltQ,_=>Self::AltA } }
        fn label(self)->&'static str { match self { Self::AltA=>"Alt+A",Self::AltQ=>"Alt+Q" } }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum RecordKey { AltZ, CtrlAltR }
    impl RecordKey {
        const ALL: [Self;2] = [Self::AltZ,Self::CtrlAltR];
        fn key(self)->&'static str { match self { Self::AltZ=>"alt_z",Self::CtrlAltR=>"ctrl_alt_r" } }
        fn from_key(s:&str)->Self { match s { "ctrl_alt_r"=>Self::CtrlAltR,_=>Self::AltZ } }
        fn label(self)->&'static str { match self { Self::AltZ=>"Alt+Z",Self::CtrlAltR=>"Ctrl+Alt+R" } }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ShortcutSettings { stop:StopKey, region:RegionKey, record:RecordKey }
    impl Default for ShortcutSettings {
        fn default()->Self { Self { stop:StopKey::Escape, region:RegionKey::AltA, record:RecordKey::AltZ } }
    }

    #[derive(Clone, Copy)]
    enum Hotkey { Show, Stop, StartRecord, ScreenshotRegion, ScreenshotFullscreen }
