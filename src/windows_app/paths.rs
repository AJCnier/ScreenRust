    fn user_profile_dir() -> PathBuf {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
    }
    fn default_screenshot_dir() -> String {
        user_profile_dir().join("Documents").join("Pictures")
            .to_string_lossy().into_owned()
    }
    fn default_output_dir() -> String {
        user_profile_dir().join("Videos").join("ScreenRust")
            .to_string_lossy().into_owned()
    }



