//! Windows only: embed the app icon and version info (VERSIONINFO) into `add-launcher.exe`.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `ADD_LAUNCHER_REQUIRE_WINRES=1` (set
//! by the release packaging) turns it into an error.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/add-launcher.ico");
    println!("cargo:rerun-if-env-changed=ADD_LAUNCHER_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/app-icon/add-launcher.ico")
        .set("ProductName", "ADD Launcher")
        .set("FileDescription", "ADD Launcher")
        .set("CompanyName", "ADD Individual Solutions Ltd")
        .set("LegalCopyright", "Copyright (c) 2026 ArtCraft Team and the ArtCraft Launcher contributors; modifications (c) 2026 ADD Individual Solutions Ltd. MIT OR Apache-2.0.")
        .set("OriginalFilename", "add-launcher.exe")
        .set("InternalName", "add-launcher");
    if let Err(e) = res.compile() {
        if std::env::var_os("ADD_LAUNCHER_REQUIRE_WINRES").is_some() {
            println!("cargo:warning=embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=add-launcher.exe built without icon/version resources: {e}");
    }
}
