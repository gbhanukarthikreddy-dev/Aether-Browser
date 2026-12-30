fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/aether.ico");
        res.set("ProductName", "Aether Browser");
        res.set("FileDescription", "Aether Browser");
        res.set("FileVersion", "0.1.0.0");
        res.set("ProductVersion", "0.1.0.0");
        res.set("OriginalFilename", "AetherBrowser.exe");
        res.set("InternalName", "AetherBrowser");
        let _ = res.compile();
    }
}
