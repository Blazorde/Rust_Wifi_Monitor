use std::time::Duration;

use anyhow::{Result, bail};
use wifi_audit_protocol::{DeviceInfo, Request, Response};

use crate::cli::Connection;
use crate::link::{DeviceLink, Timing};
use crate::port;

const RESEND_EVERY: Duration = Duration::from_millis(1000);

pub fn device_info(connection: &Connection, verbose: bool) -> Result<()> {
    let path = match &connection.port {
        Some(path) => path.clone(),
        None => port::detect()?,
    };
    let mut link = DeviceLink::new(port::open(&path, connection.baud)?);
    let timing = Timing {
        total: connection.timeout,
        resend_every: RESEND_EVERY,
    };
    let mut on_log = |line: &str| print_device_log(line, verbose);
    match link.request(&Request::GetDeviceInfo, timing, &mut on_log)? {
        Response::DeviceInfo(info) => print!("{}", render(&info, &path)),
        Response::Error { message } => bail!("la carte a répondu : {message}"),
        Response::FrameRejected { reason } => {
            bail!("la carte n'a pas pu lire la requête : {reason}")
        }
    }
    Ok(())
}

fn print_device_log(line: &str, verbose: bool) {
    if verbose {
        eprintln!("[carte] {line}");
    }
}

fn render(info: &DeviceInfo, path: &str) -> String {
    format!(
        "Firmware     {} {}\n\
         Protocole    v{}\n\
         Puce         {} {}, {} cœur(s)\n\
         Adresse MAC  {}\n\
         Port         {path}\n",
        info.firmware_name,
        info.firmware_version,
        info.protocol_version,
        info.chip_model,
        format_revision(info.chip_revision),
        info.cores,
        format_mac(info.mac),
    )
}

/// ESP-IDF encodes the revision as `major * 100 + minor`.
fn format_revision(revision: u16) -> String {
    format!("v{}.{}", revision / 100, revision % 100)
}

fn format_mac(mac: [u8; 6]) -> String {
    let parts: Vec<String> = mac.iter().map(|b| format!("{b:02X}")).collect();
    parts.join(":")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_info_is_rendered_for_a_human() {
        let info = DeviceInfo {
            firmware_name: "wifi-audit-firmware".into(),
            firmware_version: "0.1.0".into(),
            protocol_version: 1,
            chip_model: "ESP32".into(),
            chip_revision: 301,
            cores: 2,
            mac: [0x24, 0x0A, 0xC4, 0x01, 0x02, 0xAB],
        };
        let text = render(&info, "/dev/cu.usbserial-0001");
        assert!(text.contains("wifi-audit-firmware 0.1.0"));
        assert!(text.contains("ESP32 v3.1, 2 cœur(s)"));
        assert!(text.contains("24:0A:C4:01:02:AB"));
        assert!(text.contains("/dev/cu.usbserial-0001"));
    }
}
