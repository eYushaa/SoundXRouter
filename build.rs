use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=static/logo.ico");
    println!("cargo:rerun-if-changed=updater");
    println!("cargo:rustc-check-cfg=cfg(has_updater)");

    // The updater is a private, optional module: public checkouts build without it.
    if Path::new("updater/mod.rs").exists() {
        println!("cargo:rustc-cfg=has_updater");
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("static/logo.ico");
    res.set("ProductName", "SoundX Router");
    res.set("FileDescription", "SoundX Router");
    res.set("OriginalFilename", "SoundXRouter.exe");
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed Windows resources: {e}");
    }
}
