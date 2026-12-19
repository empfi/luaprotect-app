use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions, Stream};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use tao::event_loop::EventLoopProxy;

const SOCKET: &str = "dev.luaprotect.desktop.protect.v1";

fn valid(path: &Path) -> bool {
    path.is_absolute()
        && !path.to_string_lossy().starts_with(r"\\")
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lua") || ext.eq_ignore_ascii_case("luau"))
}

// Only Explorer and the local socket supply paths. Webview messages can
// request delivery of a pending file, never specify a path to read.
pub fn start(proxy: EventLoopProxy<String>) -> Option<Receiver<String>> {
    let (tx, rx) = mpsc::sync_channel(4);
    let mut args = std::env::args_os().skip(1);
    let path = if args.next().as_deref() == Some(std::ffi::OsStr::new("--protect")) {
        let path = args.next()?.into_string().ok()?;
        if !valid(Path::new(&path)) {
            return None;
        }
        Some(path)
    } else {
        None
    };
    if let Some(path) = path {
        if let Ok(name) = SOCKET.to_ns_name::<GenericNamespaced>() {
            if let Ok(mut stream) = Stream::connect(name) {
                if stream.write_all(path.as_bytes()).is_ok() {
                    return None;
                }
            }
        }
        let _ = tx.try_send(path);
    }
    let Ok(name) = SOCKET.to_ns_name::<GenericNamespaced>() else {
        return Some(rx);
    };
    if let Ok(listener) = ListenerOptions::new().name(name).create_sync() {
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut path = String::new();
                if stream.take(131072).read_to_string(&mut path).is_ok()
                    && valid(Path::new(&path))
                    && tx.try_send(path).is_ok()
                {
                    let _ = proxy.send_event("protect-arrived".into());
                }
            }
        });
    }
    Some(rx)
}

fn source(path: &Path) -> Result<serde_json::Value, &'static str> {
    if !valid(path) {
        return Err("Choose a local Lua or Luau file.");
    }
    let real = path.canonicalize().map_err(|_| "Cannot open file.")?;
    if !real.is_file()
        || real.extension() != path.extension()
        || real.to_string_lossy().starts_with(r"\\?\UNC\")
    {
        return Err("Choose a local Lua or Luau file.");
    }
    let text = super::sync::read(&real)?;
    if text.trim().is_empty() {
        return Err("File contains no code.");
    }
    Ok(serde_json::json!({"name": path.file_name().and_then(|n| n.to_str()), "text": text}))
}

pub fn deliver(path: &str, webview: &wry::WebView) {
    let data = source(Path::new(path)).unwrap_or_else(|error| serde_json::json!({"error":error}));
    let _ = webview.evaluate_script(&format!(
        "if(location.origin==='{}') window.__lpProtectFile?.({data})",
        super::DEFAULT_URL
    ));
}

pub fn register(exe: &str) -> std::io::Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    for ext in ["lua", "luau"] {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(format!(
            r"Software\Classes\SystemFileAssociations\.{ext}\shell\LuaProtect"
        ))?;
        let command = format!(r#""{exe}" --protect "%1""#);
        let (cmd, _) = key.create_subkey("command")?;
        if cmd.get_value::<String, _>("").ok().as_ref() != Some(&command) {
            key.set_value("", &"Protect with LuaProtect")?;
            key.set_value("Icon", &format!(r#""{exe}",0"#))?;
            key.set_value("MultiSelectModel", &"Single")?;
            cmd.set_value("", &command)?;
        }
    }
    Ok(())
}

#[test]
fn accepts_only_local_lua_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hello world.Luau");
    std::fs::write(&path, "print(42)").unwrap();
    let data = source(&path).unwrap();
    assert_eq!(data["name"], "hello world.Luau");
    assert_eq!(data["text"], "print(42)");
    assert!(!valid(Path::new(r"\\server\share\demo.lua")));
    assert!(!valid(&dir.path().join("script.lua.exe")));
    std::fs::write(&path, " ").unwrap();
    assert!(source(&path).is_err());
}
