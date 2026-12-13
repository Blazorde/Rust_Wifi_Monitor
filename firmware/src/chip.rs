//! Chip identity read from ESP-IDF. esp-idf-svc has no safe wrapper for
//! these two calls, so this module is the only place allowed to use
//! `unsafe` (see docs/adr/0003-unsafe-ffi-in-firmware.md).
#![allow(unsafe_code, reason = "ESP-IDF chip info and eFuse MAC have no safe wrapper")]

use esp_idf_svc::sys::{self, esp_chip_info_t};

pub struct ChipIdentity {
    pub model: &'static str,
    /// `major * 100 + minor`, for example 301 for v3.1.
    pub revision: u16,
    pub cores: u8,
    /// All zeros if the eFuse could not be read.
    pub mac: [u8; 6],
}

pub fn identify() -> ChipIdentity {
    let info = chip_info();
    ChipIdentity {
        model: model_name(info.model),
        revision: info.revision,
        cores: info.cores,
        mac: factory_mac(),
    }
}

fn chip_info() -> esp_chip_info_t {
    let mut info = esp_chip_info_t::default();
    // SAFETY: `info` is a valid, writable esp_chip_info_t owned by this frame.
    unsafe { sys::esp_chip_info(&raw mut info) };
    info
}

fn factory_mac() -> [u8; 6] {
    let mut mac = [0_u8; 6];
    // SAFETY: the function writes exactly 6 bytes into `mac`, which is 6 bytes long.
    let status = unsafe { sys::esp_efuse_mac_get_default(mac.as_mut_ptr()) };
    if status != sys::ESP_OK {
        log::warn!("could not read the factory MAC address (error {status})");
        return [0; 6];
    }
    mac
}

#[allow(
    non_upper_case_globals,
    reason = "bindgen names of the esp_chip_model_t constants"
)]
fn model_name(model: sys::esp_chip_model_t) -> &'static str {
    match model {
        sys::esp_chip_model_t_CHIP_ESP32 => "ESP32",
        _ => "unknown",
    }
}
