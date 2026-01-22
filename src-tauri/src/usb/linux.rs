#[cfg(target_os = "linux")]
pub struct LinuxMonitor { }

#[cfg(target_os = "linux")]
impl crate::usb::UsbMonitorBackend for LinuxMonitor {
    fn start(&self, app: AppHandle) {
        std::thread::spawn(move || {
            let mut enumerator = udev::Enumerator::new().unwrap();
            let mut monitor = udev::MonitorBuilder::new().unwrap()
                .match_subsystem("usb")
                .spawn().unwrap();

            for event in monitor.iter() {
                // 解析 event 转换为 UsbEvent 并调用 broadcast_event
            }
        });
    }
}