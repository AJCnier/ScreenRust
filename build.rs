fn main() {
    println!("cargo:rerun-if-changed=assets/screenrust.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/screenrust.ico");
        res.set("FileDescription", "ScreenRust 016 屏幕录制与截图");
        res.set("ProductName", "ScreenRust");
        res.set("OriginalFilename", "screenrust.exe");
        res.set("FileVersion", "0.16.0.0");
        res.set("ProductVersion", "0.16.0.0");
        res.set_language(0x0804); // zh-CN
        res.compile().expect("Windows icon/version resource compilation failed (check Windows SDK rc.exe)");
    }
}
