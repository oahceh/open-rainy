use crate::layout::{PID_USB, PID_WIRELESS, REPORT_SIZE, USAGE, USAGE_PAGE, VID};
use crate::protocol::{FRAME_HEADER, RainyError, Result};
use hidapi::{HidApi, HidDevice};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionKind {
    Usb,
    #[serde(rename = "2.4g")]
    Wireless24G,
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: String,
    pub connection: ConnectionKind,
    pub wireless: bool,
    pub product_name: String,
}

pub trait HidTransport: Send {
    fn is_wireless(&self) -> bool;
    fn connection_kind(&self) -> ConnectionKind;
    fn product_name(&self) -> &str;
    fn open(&mut self) -> Result<()>;
    fn close(&mut self);
    fn send_report(&mut self, payload: &[u8]) -> Result<()>;
    fn read_report(&mut self, timeout_ms: i32) -> Result<Option<Vec<u8>>>;
}

pub fn discover_devices() -> Result<Vec<DeviceInfo>> {
    let api = HidApi::new().map_err(|e| RainyError::Hid(e.to_string()))?;
    let mut devices = Vec::new();
    for info in api.device_list() {
        if info.vendor_id() != VID {
            continue;
        }
        let pid = info.product_id();
        if pid != PID_USB && pid != PID_WIRELESS {
            continue;
        }
        if info.usage_page() != USAGE_PAGE || info.usage() != USAGE {
            continue;
        }
        let wireless = pid == PID_WIRELESS;
        let product = info
            .product_string()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                if wireless {
                    "Rainy75 V2 - 2.4G".to_string()
                } else {
                    "Rainy75 V2 - USB".to_string()
                }
            });
        devices.push(DeviceInfo {
            path: info.path().to_string_lossy().into_owned(),
            connection: if wireless {
                ConnectionKind::Wireless24G
            } else {
                ConnectionKind::Usb
            },
            wireless,
            product_name: product,
        });
    }
    devices.sort_by_key(|d| if d.wireless { 1 } else { 0 });
    Ok(devices)
}

pub struct HidapiTransport {
    descriptor: DeviceInfo,
    device: Option<HidDevice>,
}

impl HidapiTransport {
    pub fn new(descriptor: DeviceInfo) -> Self {
        Self {
            descriptor,
            device: None,
        }
    }

    pub fn open_default() -> Result<Box<dyn HidTransport>> {
        let devices = discover_devices()?;
        let first = devices.into_iter().next().ok_or(RainyError::DeviceNotFound)?;
        Ok(Box::new(Self::new(first)))
    }
}

impl HidTransport for HidapiTransport {
    fn is_wireless(&self) -> bool {
        self.descriptor.wireless
    }

    fn connection_kind(&self) -> ConnectionKind {
        self.descriptor.connection
    }

    fn product_name(&self) -> &str {
        &self.descriptor.product_name
    }

    fn open(&mut self) -> Result<()> {
        if self.device.is_some() {
            return Ok(());
        }
        let api = HidApi::new().map_err(|e| RainyError::Hid(e.to_string()))?;
        let pid = if self.descriptor.wireless {
            PID_WIRELESS
        } else {
            PID_USB
        };
        let dev = api
            .device_list()
            .find(|info| {
                info.vendor_id() == VID
                    && info.product_id() == pid
                    && info.usage_page() == USAGE_PAGE
                    && info.usage() == USAGE
                    && info.path().to_string_lossy() == self.descriptor.path
            })
            .or_else(|| {
                api.device_list().find(|info| {
                    info.vendor_id() == VID
                        && info.product_id() == pid
                        && info.usage_page() == USAGE_PAGE
                        && info.usage() == USAGE
                })
            })
            .ok_or(RainyError::DeviceNotFound)?
            .open_device(&api)
            .map_err(|e| RainyError::Hid(format!("无法打开键盘 HID 接口: {e}")))?;

        self.device = Some(dev);
        Ok(())
    }

    fn close(&mut self) {
        self.device = None;
    }

    fn send_report(&mut self, payload: &[u8]) -> Result<()> {
        let dev = self
            .device
            .as_ref()
            .ok_or_else(|| RainyError::Hid("HID device is closed".into()))?;
        if payload.len() > REPORT_SIZE - 1 {
            return Err(RainyError::InvalidInput(format!(
                "Payload too large: {} > {}",
                payload.len(),
                REPORT_SIZE - 1
            )));
        }
        let mut buf = [0u8; REPORT_SIZE];
        buf[0] = 0x00;
        buf[1..1 + payload.len()].copy_from_slice(payload);
        dev.write(&buf)
            .map_err(|e| RainyError::Hid(format!("HID write failed: {e}")))?;
        Ok(())
    }

    fn read_report(&mut self, timeout_ms: i32) -> Result<Option<Vec<u8>>> {
        let dev = self
            .device
            .as_ref()
            .ok_or_else(|| RainyError::Hid("HID device is closed".into()))?;
        let mut buf = [0u8; REPORT_SIZE];
        let n = dev
            .read_timeout(&mut buf, timeout_ms.max(50))
            .map_err(|e| RainyError::Hid(format!("HID read failed: {e}")))?;
        if n == 0 {
            return Ok(None);
        }
        Ok(Some(normalize_hid_input_report(&buf[..n])))
    }
}

/// Normalize HID input report across Windows (Report ID stripped -> 256B starting 0xBE)
/// and drivers that include leading Report ID 0x00 (257B starting 0x00, 0xBE).
pub fn normalize_hid_input_report(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; REPORT_SIZE - 1];
    if raw.len() == REPORT_SIZE && raw[0] == 0x00 && raw[1] == FRAME_HEADER {
        out.copy_from_slice(&raw[1..REPORT_SIZE]);
    } else {
        let copy_len = raw.len().min(REPORT_SIZE - 1);
        out[..copy_len].copy_from_slice(&raw[..copy_len]);
    }
    out
}
