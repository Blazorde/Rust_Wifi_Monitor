use alloc::string::String;

use serde::{Deserialize, Serialize};

/// Messages sent by the computer to the device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    GetDeviceInfo,
}

/// Messages sent by the device to the computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    DeviceInfo(DeviceInfo),
    /// The request was understood but could not be served.
    Error {
        message: String,
    },
    /// The device could not read the frame (noise, partial line, wrong
    /// version). The request may be sent again.
    FrameRejected {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Firmware name, for example `wifi-audit-firmware`.
    pub firmware_name: String,
    /// Firmware version from its `Cargo.toml`.
    pub firmware_version: String,
    /// Protocol version compiled into the firmware.
    pub protocol_version: u16,
    /// Chip model as reported by ESP-IDF, for example `ESP32`.
    pub chip_model: String,
    /// Chip revision, for example `301` for v3.1.
    pub chip_revision: u16,
    /// Number of CPU cores.
    pub cores: u8,
    /// Factory-programmed Wi-Fi station MAC address.
    pub mac: [u8; 6],
}
