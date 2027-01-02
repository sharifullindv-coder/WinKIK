//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-env-changed=WINKIK_EXPLORER");
    println!("cargo:rustc-check-cfg=cfg(winkik_bundle)");
    let bundle = std::env::var_os("WINKIK_EXPLORER");
    if let Some(path) = &bundle {
        assert!(std::path::Path::new(path).is_absolute(), "WINKIK_EXPLORER must be absolute");
        println!("cargo:rerun-if-changed={}", path.to_string_lossy());
        println!("cargo:rustc-cfg=winkik_bundle");
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "WinKIK")
        .set("FileDescription", "WinKIK Shell")
        .set("CompanyName", "KIK")
        .set("OriginalFilename", if bundle.is_some() { "WinKIK.exe" } else { "winkik-shell.exe" })
        .set("InternalName", "winkik-shell")
        .set("LegalCopyright", "KIK and Smooth contributors, GPL-3.0-only");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        assert!(bundle.is_none(), "Release resources failed: {e}");
        println!("cargo:warning=no icon: {e}");
    }
}
