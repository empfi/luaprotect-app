use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions, Stream};
use std::io::{Read, Write};

fn route(link: &str) -> Option<&str> {
    let path = link.strip_prefix("luaprotect://")?.trim_end_matches('/');
    let root = path.split('/').next()?;
    if !matches!(
        root,
        "home" | "services" | "scripts" | "editor" | "settings" | "logs" | "hub"
    ) || path.len() > 512
        || path.split('/').any(|part| {
            part.is_empty()
                || !part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        })
    {
        return None;
    }
    Some(path)
}

// In-app updates replace the executable without running the installer.
// Only repair installed copies, never a portable build or a dev checkout.
#[cfg(windows)]
pub fn register_installed_protocol() -> std::io::Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let exe = std::env::current_exe()?;
    if !exe.with_file_name("unins000.exe").is_file() {
        return Ok(());
    }
    let Some(exe) = exe.to_str() else {
        return Ok(());
    };
    super::protect::register(exe)?;
    let (scheme, _) =
        RegKey::predef(HKEY_CURRENT_USER).create_subkey(r"Software\Classes\luaprotect")?;
    let (command, _) = scheme.create_subkey(r"shell\open\command")?;
    let expected = format!(r#""{exe}" "%1""#);
    if let Ok(existing) = command.get_value::<String, _>("") {
        if existing.is_empty() {
            command.set_value("", &expected)?;
        } else if !existing.eq_ignore_ascii_case(&expected) {
            return Ok(());
        }
    } else {
        command.set_value("", &expected)?;
    }
    if scheme.get_value::<String, _>("URL Protocol").is_err() {
        scheme.set_value("", &"URL:LuaProtect")?;
        scheme.set_value("URL Protocol", &"")?;
    }
    Ok(())
}

const SOCKET: &str = "dev.luaprotect.desktop.links.v1";

pub fn forward(link: &str) {
    if route(link).is_none() {
        return;
    }
    if let Ok(name) = SOCKET.to_ns_name::<GenericNamespaced>() {
        if let Ok(mut stream) = Stream::connect(name) {
            let _ = stream.write_all(link.as_bytes());
        }
    }
}

pub fn listen(proxy: tao::event_loop::EventLoopProxy<String>) {
    let Ok(name) = SOCKET.to_ns_name::<GenericNamespaced>() else {
        return;
    };
    let Ok(listener) = ListenerOptions::new().name(name).create_sync() else {
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut link = String::new();
            if stream.take(1024).read_to_string(&mut link).is_ok() && route(&link).is_some() {
                let _ = proxy.send_event(link);
            }
        }
    });
}

pub fn open(link: &str, window: &tao::window::Window, view: &wry::WebView) {
    let Some(path) = route(link) else { return };
    window.set_minimized(false);
    window.set_focus();
    let _ = view.evaluate_script(&format!(
        "if(location.origin==='{}' && (!window.__lpHasUnsaved?.() || confirm('Discard unsaved changes and open this link?'))) location.assign('/{}')",
        super::DEFAULT_URL, path));
}

#[test]
fn routes() {
    assert_eq!(
        route("luaprotect://services/my-id/editor/demo"),
        Some("services/my-id/editor/demo")
    );
    assert_eq!(route("luaprotect://hub/scripts"), Some("hub/scripts"));
    for bad in [
        "luaprotect://hub/scripts?redirect=evil",
        "luaprotect://hub/../login",
        "https://home",
        "luaprotect://services/../login",
        "luaprotect://scripts/%2f",
        "luaprotect://home?x",
        "luaprotect://evil.com",
        "luaprotect://scripts/'",
    ] {
        assert!(route(bad).is_none());
    }
}
