use serde::Serialize;

#[derive(Debug, Clone, serde::Serialize)]
pub struct UsbDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub enum UsbAction {
    Arrived,
    Left,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbEvent {
    pub device: UsbDevice,
    pub action: UsbAction,
}