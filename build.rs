fn main() {
    println!("cargo:rerun-if-changed=assets/virtual-desktop-top.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/virtual-desktop-top.ico");
        res.set("ProductName", "Virtual Desktop TOP");
        res.set("FileDescription", "Virtual Desktop TOP - Windows Task View hot edge launcher");
        res.set("OriginalFilename", "VirtualDesktopTOP.exe");
        res.compile().expect("Unable to embed Virtual Desktop TOP icon. Check Windows SDK (rc.exe) installation.");
    }
}
