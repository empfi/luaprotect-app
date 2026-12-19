use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions, Stream};
use std::io::{Read, Write};

fn route(link: &str) -> Option<&str> {
    let path = link.strip_prefix("luaprotect://")?.trim_end_matches('/');
    let root = path.split('/').next()?;
    if !matches!(
        root,
        "home" | "services" | "scripts" | "editor" | "settings" | "logs"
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
    for bad in [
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
