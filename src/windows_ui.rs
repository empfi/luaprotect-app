use tao::platform::windows::WindowExtWindows;
use windows::Win32::{
    Foundation::HWND,
    System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
    UI::Shell::{ITaskbarList3, TaskbarList, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL},
};
use wry::{MemoryUsageLevel, WebViewExtWindows};

#[derive(Default)]
pub struct Desktop {
    taskbar: Option<ITaskbarList3>,
    minimized: bool,
}

impl Desktop {
    pub fn visibility(&mut self, minimized: bool, page: &wry::WebView, bar: &wry::WebView) {
        if self.minimized == minimized {
            return;
        }
        self.minimized = minimized;
        let level = if minimized {
            MemoryUsageLevel::Low
        } else {
            MemoryUsageLevel::Normal
        };
        // Keep the renderer running for file events, verification and notifications.
        let _ = page.set_memory_usage_level(level);
        let _ = bar.set_memory_usage_level(level);
    }

    pub fn progress(&mut self, window: &tao::window::Window, value: &str) {
        // Wry initializes COM on this UI thread. The window outlives every call.
        let hwnd = HWND(window.hwnd() as *mut _);
        unsafe {
            if self.taskbar.is_none() {
                let Ok(taskbar): windows::core::Result<ITaskbarList3> =
                    CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                else {
                    return;
                };
                if taskbar.HrInit().is_err() {
                    return;
                }
                self.taskbar = Some(taskbar);
            }
            let Some(taskbar) = &self.taskbar else { return };
            let result = match value {
                "idle" => taskbar.SetProgressState(hwnd, TBPF_NOPROGRESS),
                "busy" => taskbar.SetProgressState(hwnd, TBPF_INDETERMINATE),
                _ => {
                    let Ok(percent @ 1..=100) = value.parse::<u64>() else {
                        return;
                    };
                    taskbar
                        .SetProgressState(hwnd, TBPF_NORMAL)
                        .and_then(|_| taskbar.SetProgressValue(hwnd, percent, 100))
                }
            };
            if result.is_err() {
                self.taskbar = None;
            }
        }
    }
}
