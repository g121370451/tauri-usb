pub mod types;
mod windows;
mod macos;
mod linux;
mod scanner;

use tauri::{AppHandle, Emitter};
use crate::usb::types::UsbEvent;

/// 跨平台监听器接口
pub trait UsbMonitorBackend {
    fn start(&self, app: AppHandle);
}

/// 工厂函数：根据平台返回具体的实现
pub fn create_monitor() -> Box<dyn UsbMonitorBackend> {
    #[cfg(target_os = "windows")]
    return Box::new(windows::WindowsMonitor::new());

    #[cfg(target_os = "macos")]
    return Box::new(macos::MacosMonitor::new(app_handle));

    #[cfg(target_os = "linux")]
    return Box::new(linux::LinuxMonitor::new(app_handle));
}

/// 辅助函数：统一发送事件到前端
pub fn broadcast_event(app: &AppHandle, event: UsbEvent) {
    let _ = app.emit("usb_event", event);
}