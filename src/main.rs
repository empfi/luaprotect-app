#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder},
};
use std::path::PathBuf;
use wry::{dpi::{LogicalPosition, LogicalSize as WLogicalSize}, NewWindowResponse, Rect, WebViewBuilder};

#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;

const DEFAULT_URL: &str = "https://dashboard.luaprotect.dev";
const TOPBAR_JS: &str = include_str!("topbar.js");
const PAGE_JS: &str = include_str!("page.js");
const BAR_H: f64 = 40.0;

/// The app only ever shows the dashboard, over https, and nothing can change that at run time:
/// the host is fixed in the binary (no argument or environment override in release builds).
/// Cloudflare's Turnstile widget is the one other host allowed, because the login form embeds it
/// as a frame and cannot work without it. Everything else opens in the normal browser.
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

/// `dashboard` is the one host the window may show. Only `about:blank` and https pages on an
/// allowed host pass: no data:, blob:, file: or other schemes.
fn is_internal(url: &str, dashboard: &str) -> bool {
    if url == "about:blank" {
        return true;
    }
    match host_of(url) {
        Some((secure, h)) => {
            (h == dashboard || ALWAYS_ALLOWED.contains(&h.as_str())) && (secure || cfg!(debug_assertions))
        }
        None => false,
    }
}

/// Hand a link to the system browser. Only web links, never file paths or other schemes.
fn open_external(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = open::that(url);
    }
}

fn window_icon() -> Option<Icon> {
    let mut reader = png::Decoder::new(include_bytes!("../assets/icon.png").as_slice())
        .read_info()
        .ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Icon::from_rgba(buf, info.width, info.height).ok()
}

/// Window geometry persisted as `{"x":..,"y":..,"w":..,"h":..}` in the OS config dir.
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
fn layout(window: &Window) -> (Rect, Rect) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let (w, h) = (size.width, size.height);
    let bar = Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: WLogicalSize::new(w, BAR_H).into() };
    let page = Rect { position: LogicalPosition::new(0.0, BAR_H).into(), size: WLogicalSize::new(w, (h - BAR_H).max(1.0)).into() };
    (bar, page)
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

fn main() -> wry::Result<()> {
    // Release builds always open the dashboard. Debug builds may point at a dev server with
    // `luaprotect-app <url>` or LUAPROTECT_URL; that override does not exist in release builds.
    #[cfg(debug_assertions)]
    let url = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("LUAPROTECT_URL").ok())
        .unwrap_or_else(|| DEFAULT_URL.to_string());
    #[cfg(not(debug_assertions))]
    let url = DEFAULT_URL.to_string();
    let dashboard = host_of(&url).map(|(_, h)| h).unwrap_or_else(|| DASHBOARD_HOST.to_string());

    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let popup_proxy = proxy.clone();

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
    let flag = |b: bool| if b { "true" } else { "false" };
    let bar_js = TOPBAR_JS
        .replace("__LP_MAC__", flag(mac))
        .replace("__LP_SPLIT__", flag(split))
        .replace("__LP_HOME__", &format!("{url:?}"));
    let page_js = PAGE_JS.replace("__LP_MAC__", flag(mac));
    let init = if split { page_js } else { bar_js.clone() };
    let home = url.clone();

    let bar_proxy = proxy.clone();
    let nav_host = dashboard.clone();
    let popup_host = dashboard.clone();
    let ipc_host = dashboard.clone();
    let loop_host = dashboard.clone();
    let builder = WebViewBuilder::new()
        .with_url(&url)
        .with_initialization_script(&init)
        .with_back_forward_navigation_gestures(true)
        .with_navigation_handler(move |u| {
            if is_internal(&u, &nav_host) {
                true
            } else {
                open_external(&u);
                false
            }
        })
        .with_new_window_req_handler(move |u, _| {
            if is_internal(&u, &popup_host) {
                // Same-site popups load in this window instead of opening a second one.
                let _ = popup_proxy.send_event(format!("goto:{u}"));
            } else {
                open_external(&u);
            }
            NewWindowResponse::Deny
        })
        .with_ipc_handler(move |req| {
            // Only the dashboard itself may drive the window.
            if host_of(&req.uri().to_string()).is_some_and(|(_, h)| h == ipc_host) {
                let _ = proxy.send_event(req.body().to_string());
            }
        });

    // Windows/macOS: the topbar is its own webview and the page gets the area below it, so the
    // page's 100vh is the real visible height. Linux injects the bar into the page instead.
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let (webview, bar_view) = {
        let (bar_r, page_r) = layout(&window);
        let page = builder.with_bounds(page_r).build_as_child(&window)?;
        let bar = WebViewBuilder::new()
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

    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                save_state(&window);
                *flow = ControlFlow::Exit;
            }
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => {
                let (bar_r, page_r) = layout(&window);
                let _ = bar_view.set_bounds(bar_r);
                let _ = webview.set_bounds(page_r);
            }
            Event::UserEvent(cmd) => match cmd.as_str() {
                "search" => {
                    let js = "(()=>{const m=/Mac/i.test(navigator.platform);const i={key:'k',code:'KeyK',keyCode:75,which:75,ctrlKey:!m,metaKey:m,bubbles:true,cancelable:true};(document.activeElement||document.body).dispatchEvent(new KeyboardEvent('keydown',i))})()";
                    let _ = webview.evaluate_script(js);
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
                other => {
                    if let Some(a) = other.strip_prefix("auth:") {
                        #[cfg(any(target_os = "windows", target_os = "macos"))]
                        let _ = bar_view.evaluate_script(&format!("window.__lpAuth&&window.__lpAuth({})", a == "1"));
                        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                        let _ = a;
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
