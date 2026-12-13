//! Serial protocol shared by the WIFI-AUDIT firmware and CLI.
//!
//! Each message is one line of UTF-8 text: the [`FRAME_PREFIX`] followed by
//! a JSON object `{"v":<version>,"body":<message>}`. Any other line on the
//! same UART is a log line. See `docs/protocol.md`.

#![no_std]

extern crate alloc;

mod error;
mod frame;
mod line_buffer;
mod message;
mod server;

pub use error::ProtocolError;
pub use frame::{Line, encode, parse_line};
pub use line_buffer::LineBuffer;
pub use message::{DeviceInfo, Request, Response};
pub use server::answer_line;

/// Version carried by every frame. Bump it on any breaking change.
pub const PROTOCOL_VERSION: u16 = 1;

/// Marks a line as a protocol frame rather than a log line.
pub const FRAME_PREFIX: &str = "@WA ";

/// Longest accepted line in bytes, prefix included, newline excluded.
pub const MAX_LINE_LEN: usize = 512;
