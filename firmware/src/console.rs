use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{AnyIOPin, InputPin, OutputPin};
use esp_idf_svc::hal::io::Write;
use esp_idf_svc::hal::uart::{Uart, UartDriver, config::Config};
use esp_idf_svc::hal::units::Hertz;
use wifi_audit_protocol::{LineBuffer, MAX_LINE_LEN, Request, Response, answer_line, encode};

const BAUD_RATE: u32 = 115_200;

/// Request/response loop on UART0, the same port that carries the ESP-IDF
/// logs. Logs are plain lines; protocol frames start with `@WA `.
pub struct Console<'d> {
    uart: UartDriver<'d>,
    lines: LineBuffer,
}

impl<'d> Console<'d> {
    pub fn new(
        uart: impl Uart + 'd,
        tx: impl OutputPin + 'd,
        rx: impl InputPin + 'd,
    ) -> anyhow::Result<Self> {
        let config = Config::new().baudrate(Hertz(BAUD_RATE));
        let no_flow_control = || Option::<AnyIOPin>::None;
        let uart = UartDriver::new(uart, tx, rx, no_flow_control(), no_flow_control(), &config)?;
        Ok(Self {
            uart,
            lines: LineBuffer::new(MAX_LINE_LEN + 2),
        })
    }

    /// Answers requests forever; returns only if the UART itself fails.
    pub fn serve(mut self, mut handler: impl FnMut(&Request) -> Response) -> anyhow::Result<()> {
        let mut chunk = [0_u8; 64];
        loop {
            // Blocks until at least one byte is there, then returns what is
            // available. With a finite timeout it would return Err(Timeout)
            // whenever the line is idle.
            let count = self.uart.read(&mut chunk, BLOCK)?;
            self.lines.push(&chunk[..count]);
            while let Some(line) = self.lines.next_line() {
                if let Some(response) = answer_line(&line, |request| handler(request)) {
                    self.send(&response)?;
                }
            }
        }
    }

    /// A response that cannot be encoded is logged and dropped: one bad
    /// answer must not stop the device from serving the next request.
    fn send(&mut self, response: &Response) -> anyhow::Result<()> {
        let mut line = match encode(response) {
            Ok(line) => line,
            Err(error) => {
                log::error!("response dropped: {error}");
                return Ok(());
            }
        };
        line.push('\n');
        self.uart.write_all(line.as_bytes())?;
        Ok(())
    }
}
