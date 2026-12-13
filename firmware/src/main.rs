mod chip;
mod console;

use esp_idf_svc::hal::peripherals::Peripherals;
use wifi_audit_protocol::{DeviceInfo, PROTOCOL_VERSION, Request, Response};

use crate::console::Console;

const FIRMWARE_NAME: &str = env!("CARGO_PKG_NAME");
const FIRMWARE_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let info = device_info();
    log::info!("{FIRMWARE_NAME} {FIRMWARE_VERSION} ready, protocol v{PROTOCOL_VERSION}");

    let peripherals = Peripherals::take()?;
    let pins = peripherals.pins;
    let console = Console::new(peripherals.uart0, pins.gpio1, pins.gpio3)?;
    console.serve(|request| handle(request, &info))
}

fn device_info() -> DeviceInfo {
    let chip = chip::identify();
    DeviceInfo {
        firmware_name: FIRMWARE_NAME.into(),
        firmware_version: FIRMWARE_VERSION.into(),
        protocol_version: PROTOCOL_VERSION,
        chip_model: chip.model.into(),
        chip_revision: chip.revision,
        cores: chip.cores,
        mac: chip.mac,
    }
}

fn handle(request: &Request, info: &DeviceInfo) -> Response {
    match request {
        Request::GetDeviceInfo => Response::DeviceInfo(info.clone()),
    }
}
