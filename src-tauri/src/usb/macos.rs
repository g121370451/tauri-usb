#[cfg(target_os = "macos")]
pub struct MacosMonitor { }

#[cfg(target_os = "macos")]
impl crate::usb::UsbMonitorBackend for MacosMonitor {
    fn start(&self, app: AppHandle) {
        // macOS 逻辑：使用通知中心（Notification Center）或 IOKit 轮询
    }
}