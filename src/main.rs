#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder},
};
mod update;
mod links;
#[cfg(windows)]
mod protect;
#[cfg(windows)]
mod windows_ui;
mod sync;
use std::path::PathBuf;
use wry::{NewWindowResponse, WebViewBuilder};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use wry::{dpi::{LogicalPosition, LogicalSize as WLogicalSize}, Rect};

#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;

const DEFAULT_URL: &str = "https://dashboard.luaprotect.dev";
const TOPBAR_JS: &str = include_str!("topbar.js");
const PAGE_JS: &str = include_str!("page.js");
#[cfg(any(target_os = "windows", target_os = "macos"))]
const BAR_H: f64 = 40.0;

/// The window only ever shows the dashboard (fixed in the binary) plus Cloudflare's Turnstile,
/// which the login form embeds. Everything else opens in the normal browser.
const DASHBOARD_HOST: &str = "dashboard.luaprotect.dev";
const ALWAYS_ALLOWED: &[&str] = &["challenges.cloudflare.com"];

fn host_of(url: &str) -> Option<(bool, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let secure = match scheme {
        "https" => true,
        "http" => false,
        _ => return None,
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or("");
    Some((secure, host.split(':').next().unwrap_or("").to_ascii_lowercase()))
}

/// Only `about:blank` and https pages on an allowed host may load.
fn is_internal(url: &str, dashboard: &str) -> bool {
    if url == "about:blank" {
        return true;
    }
    match host_of(url) {
        Some((secure, h)) => {
            (h == dashboard || ALWAYS_ALLOWED.contains(&h.as_str())) && secure
        }
        None => false,
    }
}

/// Only web links are handed to the system browser.
fn open_external(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = open::that(url);
    }
}

#[cfg(windows)]
fn window_icon() -> Option<Icon> {
    use tao::platform::windows::IconExtWindows;
    // winresource embeds the multi-size application icon at ordinal 1.
    Icon::from_resource(1, None).ok()
}

#[cfg(not(windows))]
fn window_icon() -> Option<Icon> {
    let mut reader = png::Decoder::new(include_bytes!("../assets/icon.png").as_slice())
        .read_info()
        .ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Icon::from_rgba(buf, info.width, info.height).ok()
}

fn state_path() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    Some(base.join("LuaProtect").join("window.json"))
}

fn json_num(s: &str, key: &str) -> Option<i32> {
    let rest = &s[s.find(&format!("\"{key}\":"))? + key.len() + 3..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

fn load_state() -> Option<(i32, i32, u32, u32)> {
    let s = std::fs::read_to_string(state_path()?).ok()?;
    let (w, h) = (json_num(&s, "w")?, json_num(&s, "h")?);
    (w >= 900 && h >= 600).then(|| (json_num(&s, "x").unwrap_or(0), json_num(&s, "y").unwrap_or(0), w as u32, h as u32))
}

fn save_state(window: &Window) {
    if window.is_maximized() || window.is_minimized() || window.fullscreen().is_some() {
        return;
    }
    let (Some(path), Ok(pos)) = (state_path(), window.outer_position()) else { return };
    let size = window.inner_size();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(
        path,
        format!("{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}", pos.x, pos.y, size.width, size.height),
    );
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn full(window: &Window) -> Rect {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: WLogicalSize::new(size.width, size.height).into() }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn layout(window: &Window) -> (Rect, Rect) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let (w, h) = (size.width, size.height);
    let bar = Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: WLogicalSize::new(w, BAR_H).into() };
    let page = Rect { position: LogicalPosition::new(0.0, BAR_H).into(), size: WLogicalSize::new(w, (h - BAR_H).max(1.0)).into() };
    (bar, page)
}

/// Browser, Discord and Google sign-in run in the normal browser and return through a one-time code on a loopback port.
fn b64url(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random_b64url(n: usize) -> String {
    let mut buf = vec![0u8; n];
    getrandom::fill(&mut buf).expect("system randomness unavailable");
    b64url(&buf)
}

struct PendingLogin {
    verifier: String,
}

/// Starts the browser sign-in and returns the URL to open. The listener expires after five minutes.
fn start_desktop_login(
    host: &str,
    provider: &str,
    proxy: tao::event_loop::EventLoopProxy<String>,
    generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
) -> Option<(PendingLogin, String)> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    use std::sync::atomic::Ordering;

    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).ok()?;
    listener.set_nonblocking(true).ok()?;
    let port = listener.local_addr().ok()?.port();
    let verifier = random_b64url(32);
    let state = random_b64url(16);
    let challenge = b64url(&Sha256::digest(verifier.as_bytes()));
    let my_gen = generation.fetch_add(1, Ordering::SeqCst) + 1;

    let thread_state = state.clone();
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
        while std::time::Instant::now() < deadline && generation.load(Ordering::SeqCst) == my_gen {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(100));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let target = req.lines().next().and_then(|l| l.strip_prefix("GET ")).and_then(|l| l.split(' ').next()).unwrap_or("");
            let (path, query) = target.split_once('?').unwrap_or((target, ""));
            let get = |key: &str| query.split('&').find_map(|p| p.strip_prefix(&format!("{key}=")));
            let code = get("code").filter(|c| !c.is_empty() && c.len() <= 128 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
            let ok = path == "/cb" && get("state") == Some(thread_state.as_str()) && code.is_some();
            let (status, body) = if ok {
                ("200 OK", "<!doctype html><meta charset=utf-8><title>LuaProtect</title><body style=\"margin:0;display:grid;place-items:center;height:100vh;background:#09090b;color:#f4f4f6;font:16px system-ui,sans-serif\"><p>You are signed in. You can close this tab and return to LuaProtect.</p>")
            } else {
                ("404 Not Found", "Not found")
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}", body.len());
            let _ = stream.flush();
            if let (true, Some(code)) = (ok, code) {
                let _ = proxy.send_event(format!("desktop-code:{code}"));
                return;
            }
        }
    });

    let mut url = format!("https://{host}/desktop-login?port={port}&state={state}&challenge={challenge}");
    // Without a provider the page uses the browser's LuaProtect session, or its normal login page.
    if matches!(provider, "google" | "discord") {
        url.push_str(&format!("&provider={provider}"));
    }
    Some((PendingLogin { verifier }, url))
}

fn oauth_provider(url: &str, dashboard: &str) -> Option<&'static str> {
    let rest = url.strip_prefix("https://")?.strip_prefix(dashboard)?;
    let path = rest.split(['?', '#']).next().unwrap_or("");
    match path {
        "/api/auth/discord/login" => Some("discord"),
        "/api/auth/google" => Some("google"),
        _ => None,
    }
}

fn direction(s: &str) -> Option<ResizeDirection> {
    Some(match s {
        "n" => ResizeDirection::North,
        "s" => ResizeDirection::South,
        "e" => ResizeDirection::East,
        "w" => ResizeDirection::West,
        "nw" => ResizeDirection::NorthWest,
        "ne" => ResizeDirection::NorthEast,
        "sw" => ResizeDirection::SouthWest,
        "se" => ResizeDirection::SouthEast,
        _ => return None,
    })
}

fn valid_action_key(key: &str) -> bool {
    key.len() == 36 && key.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
}

fn toast_event(cmd: &str) -> Option<(&str, Option<&str>)> {
    let (kind, key) = match cmd.split_once(':') {
        Some((kind, key)) if valid_action_key(key) => (kind, Some(key)),
        Some(_) => return None,
        None => (cmd, None),
    };
    matches!(kind, "build-ok" | "build-error" | "inbox-new" | "support-reply" | "sync-alert")
        .then_some((kind, key))
}

fn notification(event: &str) -> notify_rust::Notification {
    let (title, message) = match event {
        "build-ok" => ("Script build complete", "Your protected script is ready."),
        "build-error" => ("Script build failed", "Open the script editor to review the error."),
        "inbox-new" => ("New inbox message", "Open your LuaProtect inbox to read it."),
        "support-reply" => ("Support replied to your ticket", "Open your ticket to read the reply."),
        "sync-alert" => ("Local Sync needs attention", "Open Local Sync to review the pending action."),
        _ => ("LuaProtect update", "Open LuaProtect for details."),
    };
    let mut toast = notify_rust::Notification::new();
    toast.appname("LuaProtect").summary(title);
    // notify-rust maps subtitle to Windows text1 and body to text2.
    // Compact banners can omit text2, especially when text1 is empty.
    #[cfg(windows)]
    toast.app_id("dev.luaprotect.desktop").subtitle(message);
    #[cfg(not(windows))]
    toast.body(message);
    toast
}

fn desktop_webview() -> WebViewBuilder<'static> {
    let builder = WebViewBuilder::new();
    #[cfg(windows)]
    {
        use wry::WebViewBuilderExtWindows;
        builder.with_default_context_menus(false)
    }
    #[cfg(not(windows))]
    {
        builder.with_initialization_script(
            "window.addEventListener('contextmenu', event => event.preventDefault());",
        )
    }
}

fn main() -> wry::Result<()> {
    if let Some(link) = std::env::args().nth(1).filter(|s| s.starts_with("luaprotect://")) {
        links::forward(&link);
        return Ok(());
    }
    let url = DEFAULT_URL.to_string();
    let dashboard = host_of(&url).map(|(_, h)| h).unwrap_or_else(|| DASHBOARD_HOST.to_string());

    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    #[cfg(windows)]
    let Some(protect_files) = protect::start(proxy.clone()) else { return Ok(()) };
    links::listen(proxy.clone());
    #[cfg(windows)]
    let _ = links::register_installed_protocol();
    let (sync_tx, sync_rx) = sync::worker(proxy.clone());
    let popup_proxy = proxy.clone();

    update::cleanup();
    let update_proxy = proxy.clone();
    std::thread::spawn(move || {
        let mut check = update::UpdateCheck::default();
        loop {
            let result = check.run();
            if let Ok(Some(v)) = result {
                let _ = update_proxy.send_event(format!("update-ready:{v}"));
                break;
            }
            std::thread::sleep(check.delay(result.is_err()));
        }
    });

    let mac = cfg!(target_os = "macos");
    let mut wb = WindowBuilder::new()
        .with_title("LuaProtect")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .with_window_icon(window_icon());
    if let Some((x, y, w, h)) = load_state() {
        wb = wb.with_inner_size(PhysicalSize::new(w, h)).with_position(PhysicalPosition::new(x, y));
    }
    #[cfg(target_os = "macos")]
    {
        wb = wb
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        wb = wb.with_decorations(false);
    }
    let window = wb.build(&event_loop).expect("failed to create window");

    let split = cfg!(any(target_os = "windows", target_os = "macos"));
    let previous = state_path().and_then(|path| {
        let file = path.with_file_name("installed-version");
        let previous = std::fs::read_to_string(&file).ok();
        if previous.as_deref() != Some(update::VERSION) {
            let _ = std::fs::create_dir_all(file.parent()?);
            let _ = std::fs::write(file, update::VERSION);
        }
        previous
    });
    let updated = previous.as_deref().map_or_else(
        || std::env::args().any(|a| a == "--updated"),
        |version| update::is_newer(update::VERSION, version),
    );
    let notes: Vec<_> = include_str!("../release-notes.txt").lines()
        .map(str::trim).filter(|line| !line.is_empty()).take(3)
        .map(|line| line.chars().take(140).collect::<String>()).collect();
    let flag = |b: bool| if b { "true" } else { "false" };
    let bar_js = TOPBAR_JS
        .replace("__LP_MAC__", flag(mac))
        .replace("__LP_SPLIT__", flag(split))
        .replace("__LP_VER__", env!("CARGO_PKG_VERSION"))
        .replace("__LP_UPDATED__", &if updated { format!("'{}'", update::VERSION) } else { "''".to_string() })
        .replace("__LP_HOME__", &format!("{url:?}"))
        .replace("__LP_NOTES__", &serde_json::json!(notes).to_string());
    let page_js = PAGE_JS.replace("__LP_MAC__", flag(mac)).replace("__LP_VER__", env!("CARGO_PKG_VERSION"));
    let init = if split { page_js } else { bar_js.clone() };
    let init = format!("{init}\n;if(window===top && location.origin==='{}') window.__lpLocalSync=window.__lpDesktopActions=window.__lpBrowserLogin=1;", DEFAULT_URL);
    #[cfg(windows)]
    let init = format!("{init}\n;if(window.__lpLocalSync) window.__lpExplorer=1;");
    let home = url.clone();

    let bar_proxy = proxy.clone();
    let nav_host = dashboard.clone();
    let nav_proxy = proxy.clone();
    let popup_host = dashboard.clone();
    let ipc_host = dashboard.clone();
    let loop_host = dashboard.clone();
    let builder = desktop_webview()
        .with_url(&url)
        .with_initialization_script(&init)
        .with_back_forward_navigation_gestures(true)
        .with_navigation_handler(move |u| {
            if let Some(p) = oauth_provider(&u, &nav_host) {
                let _ = nav_proxy.send_event(format!("login:{p}"));
                return false;
            }
            if is_internal(&u, &nav_host) {
                true
            } else {
                open_external(&u);
                false
            }
        })
        .with_new_window_req_handler(move |u, _| {
            if is_internal(&u, &popup_host) {
                let _ = popup_proxy.send_event(format!("goto:{u}"));
            } else {
                open_external(&u);
            }
            NewWindowResponse::Deny
        })
        .with_ipc_handler(move |req| {
            if let Some(payload) = req.body().strip_prefix("local-sync:") {
                if req.uri().scheme_str() == Some("https") && req.uri().authority().map(|a| a.as_str()) == Some(DASHBOARD_HOST) {
                    let _ = sync_tx.try_send(payload.to_owned());
                }
                return;
            }
            if host_of(&req.uri().to_string()).is_some_and(|(_, h)| h == ipc_host) {
                let _ = proxy.send_event(req.body().to_string());
            }
        });

    // Windows/macOS: the topbar is its own webview above the page. Linux injects it into the page.
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let (webview, bar_view) = {
        let (bar_r, page_r) = layout(&window);
        let page = builder.with_bounds(page_r).build_as_child(&window)?;
        let bar = desktop_webview()
            .with_html("<!doctype html><html><head><meta charset=utf-8></head><body></body></html>")
            .with_initialization_script(&bar_js)
            .with_bounds(bar_r)
            .with_ipc_handler(move |req| {
                let _ = bar_proxy.send_event(req.body().to_string());
            })
            .build_as_child(&window)?;
        (page, bar)
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let _ = &bar_proxy;
        let vbox = window.default_vbox().expect("no gtk vbox");
        builder.build_gtk(vbox)?
    };

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if updated {
        let _ = bar_view.set_bounds(full(&window));
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let mut overlay = updated;
    let check_proxy = event_loop.create_proxy();
    let mut pill_cx = String::from("220");

    let login_gen = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let login_proxy = event_loop.create_proxy();
    let mut pending: Option<PendingLogin> = None;
    #[cfg(windows)]
    let mut desktop = windows_ui::Desktop::default();
    // A platform notification may never send a dismissal. Bound the number
    // of live response waiters even on notification servers without timeouts.
    let toast_waiters = std::sync::Arc::new(());
    let mut next_sync_focus = std::time::Instant::now();

    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            #[cfg(windows)]
            Event::MainEventsCleared => desktop.visibility(window.is_minimized(), &webview, &bar_view),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                save_state(&window);
                *flow = ControlFlow::Exit;
            }
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => {
                let (bar_r, page_r) = layout(&window);
                let _ = bar_view.set_bounds(if overlay { full(&window) } else { bar_r });
                let _ = webview.set_bounds(page_r);
            }
            Event::Opened { urls } => {
                for url in urls { links::open(url.as_str(), &window, &webview); }
            }
            Event::UserEvent(cmd) => match cmd.as_str() {
                #[cfg(windows)]
                "protect-arrived" => {
                    window.set_minimized(false);
                    window.set_focus();
                    let _ = webview.evaluate_script("window.__lpRequestProtect?.()");
                }
                #[cfg(windows)]
                "protect-ready" => {
                    if let Ok(path) = protect_files.try_recv() {
                        protect::deliver(&path, &webview);
                    }
                }
                "sync-focus" => {
                    let now = std::time::Instant::now();
                    if now >= next_sync_focus {
                        next_sync_focus = now + std::time::Duration::from_secs(8);
                        window.set_minimized(false);
                        window.set_focus();
                        let _ = webview.focus();
                    }
                }
                "open-sync" => {
                    let _ = webview.evaluate_script("window.dispatchEvent(new Event('lp-open-sync'))");
                }
                "sync-idle" | "sync-active" | "sync-attention" | "sync-hide" => {
                    let js = format!("window.__lpSyncStatus?.('{}')", &cmd[5..]);
                    #[cfg(any(target_os = "windows", target_os = "macos"))]
                    let _ = bar_view.evaluate_script(&js);
                    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                    let _ = webview.evaluate_script(&js);
                }
                "sync-change" => {
                    let _ = webview.evaluate_script("window.dispatchEvent(new Event('lp-sync-change'))");
                }
                "sync-reply" => {
                    if let Ok(reply) = sync_rx.try_recv() {
                        let _ = webview.evaluate_script(&format!("if(location.origin==='{}') window.__lpSyncReply?.({});",DEFAULT_URL,reply));
                    }
                }
                link if link.starts_with("luaprotect://") => links::open(link, &window, &webview),
                #[cfg(windows)]
                action if action.starts_with("taskbar:") => desktop.progress(&window, &action[8..]),
                action if action.starts_with("toast-open:") => {
                    let key = &action[11..];
                    if valid_action_key(key) {
                        window.set_minimized(false);
                        window.set_focus();
                        let _ = webview.evaluate_script(&format!(
                            "if(location.origin==='{}') window.__lpOpenNotification?.('{}')", DEFAULT_URL, key));
                    }
                }
                event if toast_event(event).is_some() => {
                    let proxy = check_proxy.clone();
                    let waiter = (std::sync::Arc::strong_count(&toast_waiters) <= 16)
                        .then(|| toast_waiters.clone());
                    std::thread::spawn(move || {
                        let Some((kind, key)) = toast_event(&cmd) else { return };
                        let key = key.filter(|_| waiter.is_some());
                        let mut toast = notification(kind);
                        if key.is_some() {
                            #[cfg(target_os = "linux")]
                            toast.action("default", "Open");
                            #[cfg(not(target_os = "linux"))]
                            toast.action("open", match kind {
                                "inbox-new" => "Open inbox",
                                "support-reply" => "Open ticket",
                                "sync-alert" => "Open Local Sync",
                                _ => "Open script",
                            });
                        }
                        if let Ok(handle) = toast.show() {
                            if let Some(key) = key {
                                let _ = handle.wait_for_response(|response: &notify_rust::NotificationResponse| {
                                    use notify_rust::NotificationResponse::{Default, Action};
                                    if matches!(response, Default | Action(_)) {
                                        let _ = proxy.send_event(format!("toast-open:{key}"));
                                    }
                                });
                            }
                        }
                    });
                }
                "back" => { let _ = webview.evaluate_script("history.back()"); }
                "forward" => { let _ = webview.evaluate_script("history.forward()"); }
                "reload" => { let _ = webview.evaluate_script("location.reload()"); }
                "home" => { let _ = webview.load_url(&home); }
                "min" => window.set_minimized(true),
                "max" => window.set_maximized(!window.is_maximized()),
                "close" => {
                    save_state(&window);
                    *flow = ControlFlow::Exit;
                }
                "fullscreen" => {
                    let fs = window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                    window.set_fullscreen(fs);
                }
                "drag" => { let _ = window.drag_window(); }
                "update-unsaved" => {
                    let _ = webview.evaluate_script(&format!("window.__lpConfirmUpdate && window.__lpConfirmUpdate({pill_cx})"));
                }
                "update-go" => {
                    if update::apply().is_ok() {
                        save_state(&window);
                        *flow = ControlFlow::Exit;
                    }
                }
                "updated-done" => {
                    #[cfg(any(target_os = "windows", target_os = "macos"))]
                    {
                        overlay = false;
                        let (bar_r, _) = layout(&window);
                        let _ = bar_view.set_bounds(bar_r);
                    }
                }
                other if other.strip_prefix("update:").is_some_and(|v| !v.is_empty() && v.len() <= 5 && v.bytes().all(|b| b.is_ascii_digit())) => {
                    pill_cx = other["update:".len()..].to_string();
                    let proxy = check_proxy.clone();
                    let ask = webview.evaluate_script_with_callback(
                        "(window.__lpHasUnsaved && window.__lpHasUnsaved()) ? '1' : '0'",
                        move |r| {
                            let _ = proxy.send_event(if r.contains('1') { "update-unsaved" } else { "update-go" }.to_string());
                        },
                    );
                    if ask.is_err() {
                        let _ = check_proxy.send_event("update-go".to_string());
                    }
                }
                other => {
                    if let Some(v) = other.strip_prefix("update-ready:").filter(|v| v.len() <= 32 && v.bytes().all(|b| b.is_ascii_digit() || b == b'.')) {
                        let js = format!("window.__lpUpd='{v}';window.__lpUpdate&&window.__lpUpdate('{v}')");
                        #[cfg(any(target_os = "windows", target_os = "macos"))]
                        let _ = bar_view.evaluate_script(&js);
                        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                        let _ = webview.evaluate_script(&js);
                    } else if let Some(p) = other.strip_prefix("login:") {
                        pending = None;
                        if let Some((login, url)) = start_desktop_login(&loop_host, p, login_proxy.clone(), login_gen.clone()) {
                            pending = Some(login);
                            open_external(&url);
                        }
                    } else if let Some(code) = other.strip_prefix("desktop-code:").filter(|c| c.len() <= 128 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) {
                        if let Some(login) = pending.take() {
                            let _ = webview.load_url(&format!(
                                "https://{loop_host}/api/auth/desktop/exchange?code={code}&verifier={}",
                                login.verifier
                            ));
                            window.set_focus();
                        }
                    } else if let Some(u) = other.strip_prefix("goto:") {
                        if is_internal(u, &loop_host) {
                            let _ = webview.load_url(u);
                        }
                    } else if let Some(d) = other.strip_prefix("resize:").and_then(direction) {
                        let _ = window.drag_resize_window(d);
                    }
                }
            },
            _ => {}
        }
    });
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use tao::platform::windows::EventLoopBuilderExtWindows;

    fn get(port: u16, target: &str) -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {target} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn only_known_events_and_opaque_notification_keys() {
        let key = "550e8400-e29b-41d4-a716-446655440000";
        let cmd = format!("build-ok:{key}");
        assert_eq!(toast_event(&cmd), Some(("build-ok", Some(key))));
        assert_eq!(toast_event("support-reply"), Some(("support-reply", None)));
        assert!(toast_event("build-error:javascript:alert(1)").is_none());
        assert!(toast_event("unknown").is_none());
        assert!(!valid_action_key("';alert(1);//"));
    }

    #[test]
    fn compact_notifications_show_the_event_and_first_message_line() {
        for event in ["build-ok", "build-error", "inbox-new", "support-reply", "sync-alert"] {
            let toast = super::notification(event);
            assert!(!toast.summary.trim().is_empty());
            assert_ne!(toast.summary, "LuaProtect");
            #[cfg(windows)]
            assert!(!toast.subtitle.as_deref().unwrap_or_default().trim().is_empty());
            #[cfg(not(windows))]
            assert!(!toast.body.trim().is_empty());
        }
    }

    #[test]
    fn loopback_accepts_only_the_matching_state() {
        let el = EventLoopBuilder::<String>::with_user_event().with_any_thread(true).build();
        let gen = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let (login, url) = start_desktop_login("dashboard.luaprotect.dev", "discord", el.create_proxy(), gen).unwrap();
        assert!(login.verifier.len() >= 43);
        assert!(url.ends_with("&provider=discord"));
        let (_, plain) = start_desktop_login("dashboard.luaprotect.dev", "browser", el.create_proxy(), Default::default()).unwrap();
        assert!(!plain.contains("provider="));
        let q = url.split_once('?').unwrap().1;
        let val = |k: &str| q.split('&').find_map(|p| p.strip_prefix(&format!("{k}="))).unwrap().to_string();
        let (port, state) = (val("port").parse::<u16>().unwrap(), val("state"));
        assert_eq!(val("challenge").len(), 43);
        assert!(get(port, "/cb?code=abc&state=wrong").starts_with("HTTP/1.1 404"));
        assert!(get(port, "/favicon.ico").starts_with("HTTP/1.1 404"));
        assert!(get(port, &format!("/cb?code=abc&state={state}")).starts_with("HTTP/1.1 200"));
    }

    #[cfg(windows)]
    #[test]
    fn embedded_window_icon_loads() {
        assert!(window_icon().is_some());
    }

    #[test]
    fn only_the_oauth_buttons_start_a_login() {
        let d = "dashboard.luaprotect.dev";
        assert_eq!(oauth_provider("https://dashboard.luaprotect.dev/api/auth/discord/login?redirect=%2F", d), Some("discord"));
        assert_eq!(oauth_provider("https://dashboard.luaprotect.dev/api/auth/google", d), Some("google"));
        assert_eq!(oauth_provider("https://dashboard.luaprotect.dev/api/auth/me", d), None);
        assert_eq!(oauth_provider("https://evil.example/api/auth/google", d), None);
        assert!(!is_internal("https://dashboard.luaprotect.dev.evil.example/", d));
        assert!(!is_internal("http://dashboard.luaprotect.dev/", d));
        assert!(!is_internal("data:text/html,hi", d));
    }
}
