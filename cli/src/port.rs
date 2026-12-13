use std::time::Duration;

use anyhow::{Context, Result, bail};
use serialport::{SerialPort, SerialPortType};

/// Short read timeout so the request loop can check its deadline often.
const READ_TIMEOUT: Duration = Duration::from_millis(50);

pub fn open(path: &str, baud: u32) -> Result<Box<dyn SerialPort>> {
    let mut port = serialport::new(path, baud)
        .timeout(READ_TIMEOUT)
        .open()
        .with_context(|| format!("impossible d'ouvrir le port {path}"))?;
    release_reset_lines(port.as_mut())?;
    Ok(port)
}

/// On ESP32 dev boards, DTR and RTS drive the EN and IO0 pins through the
/// auto-reset circuit. Both low lets the firmware run normally.
fn release_reset_lines(port: &mut dyn SerialPort) -> Result<()> {
    port.write_data_terminal_ready(false)
        .context("impossible de régler la ligne DTR")?;
    port.write_request_to_send(false)
        .context("impossible de régler la ligne RTS")?;
    Ok(())
}

/// Picks the only USB serial port, or explains why it cannot.
pub fn detect() -> Result<String> {
    let ports = serialport::available_ports()
        .context("impossible de lister les ports série")?;
    let candidates = usb_candidates(ports);
    match candidates.as_slice() {
        [only] => Ok(only.clone()),
        [] => bail!(
            "aucune carte USB détectée : branche la carte avec un câble \
             de données, ou indique le port avec --port"
        ),
        many => bail!(
            "plusieurs ports USB trouvés ({}), choisis-en un avec --port",
            many.join(", ")
        ),
    }
}

/// On macOS each device shows up twice; `/dev/cu.*` is the one to open
/// from a program, `/dev/tty.*` waits for a carrier signal.
fn usb_candidates(ports: Vec<serialport::SerialPortInfo>) -> Vec<String> {
    ports
        .into_iter()
        .filter(|p| matches!(p.port_type, SerialPortType::UsbPort(_)))
        .map(|p| p.port_name)
        .filter(|name| !name.starts_with("/dev/tty."))
        .collect()
}
