use alloc::{format, string::String};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{FRAME_PREFIX, MAX_LINE_LEN, PROTOCOL_VERSION, ProtocolError};

/// One line read from the serial port.
#[derive(Debug, PartialEq, Eq)]
pub enum Line<'a, T> {
    /// A protocol frame, decoded.
    Message(T),
    /// Anything else, such as an ESP-IDF log line, borrowed as is.
    Log(&'a str),
}

#[derive(Serialize)]
struct OutgoingFrame<'a, T> {
    v: u16,
    body: &'a T,
}

#[derive(Deserialize)]
struct IncomingFrame<T> {
    body: T,
}

#[derive(Deserialize)]
struct VersionProbe {
    v: u64,
}

/// Encodes a message as one frame line, without the trailing newline.
pub fn encode<T: Serialize>(message: &T) -> Result<String, ProtocolError> {
    let frame = OutgoingFrame {
        v: PROTOCOL_VERSION,
        body: message,
    };
    let json = serde_json::to_string(&frame)?;
    let line = format!("{FRAME_PREFIX}{json}");
    check_length(&line)?;
    Ok(line)
}

/// Splits a line into a protocol frame or a log line.
///
/// The line may still end with `\r` or `\n`; they are ignored.
pub fn parse_line<T: DeserializeOwned>(
    line: &str,
) -> Result<Line<'_, T>, ProtocolError> {
    let line = line.trim_end_matches(['\r', '\n']);
    let Some(json) = line.strip_prefix(FRAME_PREFIX) else {
        return Ok(Line::Log(line));
    };
    check_length(line)?;
    check_version(json)?;
    let frame: IncomingFrame<T> = serde_json::from_str(json)?;
    Ok(Line::Message(frame.body))
}

fn check_length(line: &str) -> Result<(), ProtocolError> {
    if line.len() > MAX_LINE_LEN {
        return Err(ProtocolError::LineTooLong {
            len: line.len(),
            max: MAX_LINE_LEN,
        });
    }
    Ok(())
}

fn check_version(json: &str) -> Result<(), ProtocolError> {
    let probe: VersionProbe = serde_json::from_str(json)?;
    if probe.v != u64::from(PROTOCOL_VERSION) {
        return Err(ProtocolError::UnsupportedVersion { found: probe.v });
    }
    Ok(())
}
