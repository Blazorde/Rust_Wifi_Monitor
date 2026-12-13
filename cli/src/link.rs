use std::io::{self, ErrorKind, Read, Write};
use std::time::{Duration, Instant};

use wifi_audit_protocol::{
    Line, LineBuffer, ProtocolError, Request, Response, encode, parse_line,
};

/// Device log lines can be long; anything longer is cut into pieces.
const LINE_CAPACITY: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("aucune réponse de la carte après {0:?}")]
    Timeout(Duration),
    #[error("aucune réponse valide de la carte après {after:?} : {last}")]
    NoValidAnswer { last: String, after: Duration },
    #[error("réponse illisible de la carte : {0}")]
    Protocol(#[from] ProtocolError),
    #[error("erreur de communication série : {0}")]
    Io(#[from] io::Error),
}

/// How long to wait for an answer, and how often to send the request
/// again. Opening the port can reset the board, so the first request may
/// arrive while it is still booting.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub total: Duration,
    pub resend_every: Duration,
}

/// Request and response exchange over any byte stream: a real serial
/// port in the binary, an in-memory fake in tests.
pub struct DeviceLink<P> {
    port: P,
    reader: LineBuffer,
    /// Last garbled or rejected exchange, shown if the request times out.
    last_problem: Option<String>,
}

impl<P: Read + Write> DeviceLink<P> {
    pub fn new(port: P) -> Self {
        Self {
            port,
            reader: LineBuffer::new(LINE_CAPACITY),
            last_problem: None,
        }
    }

    /// Sends `request` until a response arrives or `timing.total` runs
    /// out. Device log lines seen meanwhile go to `on_log`. Garbled
    /// frames and rejected requests, common while the board boots, are
    /// reported to `on_log` and the request is sent again.
    pub fn request(
        &mut self,
        request: &Request,
        timing: Timing,
        on_log: &mut impl FnMut(&str),
    ) -> Result<Response, LinkError> {
        self.last_problem = None;
        let deadline = Instant::now() + timing.total;
        let mut next_send = Instant::now();
        while Instant::now() < deadline {
            if Instant::now() >= next_send {
                self.send(request)?;
                next_send = Instant::now() + timing.resend_every;
            }
            if let Some(response) = self.poll(on_log)? {
                return Ok(response);
            }
        }
        Err(self.give_up(timing.total))
    }

    fn give_up(&mut self, after: Duration) -> LinkError {
        match self.last_problem.take() {
            Some(last) => LinkError::NoValidAnswer { last, after },
            None => LinkError::Timeout(after),
        }
    }

    fn send(&mut self, request: &Request) -> Result<(), LinkError> {
        let line = encode(request)?;
        self.port.write_all(line.as_bytes())?;
        self.port.write_all(b"\n")?;
        self.port.flush()?;
        Ok(())
    }

    fn poll(
        &mut self,
        on_log: &mut impl FnMut(&str),
    ) -> Result<Option<Response>, LinkError> {
        self.read_available()?;
        while let Some(text) = self.reader.next_line() {
            if let Some(response) = self.classify(&text, on_log)? {
                return Ok(Some(response));
            }
        }
        Ok(None)
    }

    /// Returns the line's response if it ends the exchange.
    fn classify(
        &mut self,
        text: &str,
        on_log: &mut impl FnMut(&str),
    ) -> Result<Option<Response>, LinkError> {
        let note = match parse_line::<Response>(text) {
            Ok(Line::Message(Response::FrameRejected { reason })) => {
                self.note_problem(format!("requête rejetée : {reason}"))
            }
            Ok(Line::Message(response)) => return Ok(Some(response)),
            Ok(Line::Log(log)) => log.to_owned(),
            Err(e @ ProtocolError::UnsupportedVersion { .. }) => {
                return Err(e.into());
            }
            Err(e) => self.note_problem(format!("trame illisible : {e}")),
        };
        on_log(&note);
        Ok(None)
    }

    fn note_problem(&mut self, note: String) -> String {
        self.last_problem = Some(note.clone());
        note
    }

    fn read_available(&mut self) -> Result<(), LinkError> {
        let mut chunk = [0_u8; 256];
        match self.port.read(&mut chunk) {
            Ok(count) => self.reader.push(&chunk[..count]),
            Err(e) if is_no_data(&e) => {}
            Err(e) => return Err(e.into()),
        }
        Ok(())
    }
}

fn is_no_data(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
    )
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    const BOOT_LOG: &str =
        include_str!("../../protocol/tests/fixtures/boot_log.txt");

    /// Serial port double: hands out `incoming` in small chunks, then
    /// times out like a real port with nothing to read.
    struct FakePort {
        incoming: VecDeque<u8>,
        written: Vec<u8>,
    }

    impl FakePort {
        fn with_incoming(text: &str) -> Self {
            Self {
                incoming: text.bytes().collect(),
                written: Vec::new(),
            }
        }
    }

    impl Read for FakePort {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.incoming.is_empty() {
                return Err(ErrorKind::TimedOut.into());
            }
            let count = buf.len().min(7).min(self.incoming.len());
            for slot in &mut buf[..count] {
                *slot = self.incoming.pop_front().unwrap();
            }
            Ok(count)
        }
    }

    impl Write for FakePort {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn timing(total_ms: u64, resend_ms: u64) -> Timing {
        Timing {
            total: Duration::from_millis(total_ms),
            resend_every: Duration::from_millis(resend_ms),
        }
    }

    #[test]
    fn device_info_is_found_after_boot_logs() {
        let mut link = DeviceLink::new(FakePort::with_incoming(BOOT_LOG));
        let mut logs = Vec::new();
        let mut on_log = |l: &str| logs.push(l.to_owned());
        let response = link
            .request(&Request::GetDeviceInfo, timing(1000, 500), &mut on_log)
            .unwrap();
        let Response::DeviceInfo(info) = response else {
            panic!("expected device info, got {response:?}");
        };
        assert_eq!(info.chip_model, "ESP32");
        assert!(logs.iter().any(|l| l.contains("cpu_start")));
        assert_eq!(
            link.port.written,
            b"@WA {\"v\":1,\"body\":{\"type\":\"get_device_info\"}}\n"
        );
    }

    #[test]
    fn silent_device_times_out_after_resending() {
        let mut link = DeviceLink::new(FakePort::with_incoming(""));
        let err = link
            .request(&Request::GetDeviceInfo, timing(120, 50), &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, LinkError::Timeout(_)));
        let sent = link.port.written.split(|&b| b == b'\n');
        // Sends at 0, 50 and 100 ms; a slow machine may skip the last.
        let count = sent.filter(|l| !l.is_empty()).count();
        assert!((2..=3).contains(&count), "sent {count} requests");
    }

    #[test]
    fn newer_firmware_protocol_is_reported() {
        let line = "@WA {\"v\":2,\"body\":{\"type\":\"device_info\"}}\n";
        let mut device = DeviceLink::new(FakePort::with_incoming(line));
        let err = device
            .request(&Request::GetDeviceInfo, timing(500, 500), &mut |_| {})
            .unwrap_err();
        let LinkError::Protocol(inner) = err else {
            panic!("expected a protocol error, got {err:?}");
        };
        assert!(matches!(
            inner,
            ProtocolError::UnsupportedVersion { found: 2 }
        ));
    }

    #[test]
    fn device_error_is_returned_as_a_response() {
        let error = Response::Error {
            message: "scan already running".into(),
        };
        let line = format!("{}\n", encode(&error).unwrap());
        let mut device = DeviceLink::new(FakePort::with_incoming(&line));
        let response = device
            .request(&Request::GetDeviceInfo, timing(500, 500), &mut |_| {})
            .unwrap();
        assert_eq!(response, error);
    }
    fn rejected_line() -> String {
        let rejected = Response::FrameRejected {
            reason: "malformed frame".into(),
        };
        format!("{}\n", encode(&rejected).unwrap())
    }

    #[test]
    fn garbled_boot_frames_do_not_end_the_exchange() {
        let mut incoming = String::from("@WA {\"v\":1,\"bo\x01\n");
        incoming.push_str(&rejected_line());
        incoming.push_str(BOOT_LOG);
        let mut device = DeviceLink::new(FakePort::with_incoming(&incoming));
        let mut logs = Vec::new();
        let mut on_log = |l: &str| logs.push(l.to_owned());
        let response = device
            .request(&Request::GetDeviceInfo, timing(1000, 500), &mut on_log)
            .unwrap();
        assert!(matches!(response, Response::DeviceInfo(_)));
        assert!(logs.iter().any(|l| l.starts_with("trame illisible")));
        assert!(logs.iter().any(|l| l.starts_with("requête rejetée")));
    }

    #[test]
    fn repeated_rejection_is_reported_after_timeout() {
        let incoming = rejected_line();
        let mut device = DeviceLink::new(FakePort::with_incoming(&incoming));
        let err = device
            .request(&Request::GetDeviceInfo, timing(100, 500), &mut |_| {})
            .unwrap_err();
        assert!(
            matches!(&err, LinkError::NoValidAnswer { last, .. }
                if last == "requête rejetée : malformed frame"),
            "got {err:?}"
        );
    }

    #[test]
    fn unreadable_response_is_explained_after_timeout() {
        let line = "@WA {\"v\":1,\"body\":{\"type\":\"device_info\"}}\n";
        let mut device = DeviceLink::new(FakePort::with_incoming(line));
        let err = device
            .request(&Request::GetDeviceInfo, timing(100, 500), &mut |_| {})
            .unwrap_err();
        let message = err.to_string();
        assert!(message.contains("trame illisible"), "got {message}");
    }
}
