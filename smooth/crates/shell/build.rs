//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "WinKIK")
        .set("FileDescription", "WinKIK Shell")
        .set("CompanyName", "KIK")
        .set("OriginalFilename", "winkik-shell.exe")
        .set("InternalName", "winkik-shell")
        .set("LegalCopyright", "KIK and Smooth contributors, GPL-3.0-only");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
