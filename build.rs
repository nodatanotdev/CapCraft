fn main() {
    println!("cargo:rerun-if-changed=assets/capcraft.ico");
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    {
        if !std::path::Path::new("assets/capcraft.ico").exists() {
            return;
        }
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/capcraft.ico").set("ProductName", "CapCraft").set("FileDescription", "CapCraft - editor video").set_language(0x0421);
        if let Err(e) = r.compile() {
            println!("cargo:warning=ikon exe dilewati: {e}");
        }
    }
}
