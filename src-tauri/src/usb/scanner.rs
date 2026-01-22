use rusb::{Context, UsbContext};
use crate::usb::types::UsbDevice;

pub const ALLOWED_DEVICES: &[(u16, u16)] = &[
    (0x3633, 0x0027),
    (0x381c, 0x0002),
];

pub fn get_current_devices() -> Vec<UsbDevice> {
    let mut list = Vec::new();
    if let Ok(context) = Context::new() {
        if let Ok(devices) = context.devices() {
            for device in devices.iter() {
                if let Ok(desc) = device.device_descriptor() {
                    let handle = device.open().ok();
                    list.push(UsbDevice {
                        vendor_id: desc.vendor_id(),
                        product_id: desc.product_id(),
                        manufacturer: handle.as_ref().and_then(|h| h.read_manufacturer_string_ascii(&desc).ok()),
                        product: handle.as_ref().and_then(|h| h.read_product_string_ascii(&desc).ok()),
                        serial_number: handle.as_ref().and_then(|h| h.read_serial_number_string_ascii(&desc).ok()),
                    });
                }
            }
        }
    }
    list
}