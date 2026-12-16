fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "LuaProtect");
        res.set("FileDescription", "LuaProtect");
        res.set("InternalName", "LuaProtect");
        res.set("OriginalFilename", "LuaProtect.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed exe icon: {e}");
        }
    }
}
