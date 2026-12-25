fn main() {
    println!("cargo:rerun-if-changed=assets/Toolkit.manifest");
    let mut r=winresource::WindowsResource::new();
    r.set_icon("assets/hope-toolkit.ico").set_manifest_file("assets/Toolkit.manifest").set("ProductName","Hope Windows Toolkit").set("FileDescription","Hope Windows Toolkit — Windows setup and diagnostics").set("OriginalFilename","HopeWindowsToolkit.exe");
    r.compile().expect("Windows resource compilation");
}

