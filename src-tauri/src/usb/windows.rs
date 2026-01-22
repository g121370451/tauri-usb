use crate::usb::scanner::{ALLOWED_DEVICES, get_current_devices};
use crate::usb::types::{UsbAction, UsbDevice, UsbEvent};
use once_cell::sync::Lazy;
#[cfg(target_os = "windows")]
use std::ptr::null;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};
#[cfg(target_os = "windows")]
use windows_sys::{
    core::GUID,
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
}; // 需要在 Cargo.toml 添加 lazy_static

static DEVICE_CACHE: Lazy<Mutex<Vec<UsbDevice>>> = Lazy::new(|| Mutex::new(Vec::new()));

pub struct WindowsMonitor {}

#[cfg(target_os = "windows")]
const GUID_DEVINTERFACE_USB_DEVICE: GUID = GUID {
    data1: 0xA5DCBF10,
    data2: 0x6530,
    data3: 0x11D2,
    data4: [0x90, 0x1F, 0x00, 0xC0, 0x4F, 0xB9, 0x51, 0xED],
};

impl WindowsMonitor {
    pub fn new() -> Self {
        Self {}
    }
    fn get_filtered_snapshot() -> Vec<UsbDevice> {
        get_current_devices()
            .into_iter()
            .filter(|dev| {
                ALLOWED_DEVICES
                    .iter()
                    .any(|(vid, pid)| *vid == dev.vendor_id && *pid == dev.product_id)
            })
            .collect()
    }
}

impl crate::usb::UsbMonitorBackend for WindowsMonitor {
    fn start(&self, app_handle: AppHandle) {
        {
            let mut cache = DEVICE_CACHE.lock().unwrap();
            *cache = Self::get_filtered_snapshot();
            println!("USB Monitor 初始化完成，当前已存在目标设备: {} 个", cache.len());
        }
        std::thread::spawn(move || {
            unsafe {
                // 1. 注册窗口类
                let class_name = "USB_MONITOR_CLASS\0".as_ptr() as *const u8;
                let wnd_class = WNDCLASSA {
                    lpfnWndProc: Some(wnd_proc),
                    hInstance: 0,
                    lpszClassName: class_name,
                    ..std::mem::zeroed()
                };
                RegisterClassA(&wnd_class);

                // 2. 创建消息专用窗口 (HWND_MESSAGE)
                // 这种窗口不可见，且不属于任何 UI 层级
                let hwnd = CreateWindowExA(
                    0,
                    class_name,
                    null(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    -3isize as HWND, // HWND_MESSAGE
                    0,
                    0,
                    null(),
                );

                if hwnd == 0 {
                    return;
                }

                let notification_filter = DEV_BROADCAST_DEVICEINTERFACE_A {
                    dbcc_size: std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_A>() as u32,
                    dbcc_devicetype: 0x00000005, // DBT_DEVTYP_DEVICEINTERFACE
                    dbcc_reserved: 0,
                    dbcc_classguid: GUID_DEVINTERFACE_USB_DEVICE,
                    dbcc_name: [0; 1],
                };

                RegisterDeviceNotificationA(
                    hwnd as HANDLE,
                    &notification_filter as *const _ as *const _,
                    0x00000000, // DEVICE_NOTIFY_WINDOW_HANDLE
                );

                // 将 AppHandle 存入窗口的自定义数据中，方便 wnd_proc 使用
                SetWindowLongPtrA(
                    hwnd,
                    GWLP_USERDATA,
                    Box::into_raw(Box::new(app_handle)) as isize,
                );

                // 3. 消息循环
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageA(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageA(&msg);
                }
            }
        });
    }
}

// 窗口过程回调：处理系统消息
#[cfg(target_os = "windows")]
extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    const WM_DEVICECHANGE: u32 = 0x0219;
    const DBT_DEVICEARRIVAL: usize = 0x8000;
    const DBT_DEVICEREMOVECOMPLETE: usize = 0x8004;
    println!("Windows: msg {}", msg);
    if msg == WM_DEVICECHANGE {
        let app_ptr = unsafe { GetWindowLongPtrA(hwnd, GWLP_USERDATA) as *mut AppHandle };
        if !app_ptr.is_null() {
            let app = unsafe { &*app_ptr };

            match wparam {
                DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE => {
                    let current_list = get_current_devices();
                    let mut cache = DEVICE_CACHE.lock().unwrap();
                    if wparam == DBT_DEVICEARRIVAL {
                        // 找出 current 中有，但 cache 中没有的
                        for dev in &current_list {
                            if !cache.iter().any(|c| {
                                c.vendor_id == dev.vendor_id
                                    && c.product_id == dev.product_id
                                    && c.serial_number == dev.serial_number
                            }) {
                                println!(
                                    "检测到插入: {:?}, PID: {:x}",
                                    dev.product, dev.product_id
                                );
                                let _ = app.emit(
                                    "usb_event",
                                    UsbEvent {
                                        device: dev.clone(),
                                        action: UsbAction::Arrived,
                                    },
                                );
                            }
                        }
                    } else {
                        // 找出 cache 中有，但 current 中没有的
                        for dev in cache.iter() {
                            if !current_list.iter().any(|c| {
                                c.vendor_id == dev.vendor_id
                                    && c.product_id == dev.product_id
                                    && c.serial_number == dev.serial_number
                            }) {
                                println!(
                                    "检测到拔出: {:?}, PID: {:x}",
                                    dev.product, dev.product_id
                                );
                                let _ = app.emit(
                                    "usb_event",
                                    UsbEvent {
                                        device: dev.clone(),
                                        action: UsbAction::Left,
                                    },
                                );
                            }
                        }
                    }
                    *cache = current_list;
                }
                _ => {}
            }
        }
    }
    unsafe { DefWindowProcA(hwnd, msg, wparam, lparam) }
}
