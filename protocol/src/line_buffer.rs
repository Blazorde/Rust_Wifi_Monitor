use alloc::{string::String, vec::Vec};

/// Rebuilds text lines from the byte chunks a serial port returns.
///
/// Bytes that pile up past `capacity` without a newline are handed out
/// as one line, so a peer that never sends `\n` cannot grow memory
/// without bound.
#[derive(Debug)]
pub struct LineBuffer {
    pending: Vec<u8>,
    capacity: usize,
}

impl LineBuffer {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            pending: Vec::new(),
            capacity,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
    }

    /// Returns the next complete line, newline included, if any.
    /// Invalid UTF-8 is replaced with U+FFFD rather than dropped.
    pub fn next_line(&mut self) -> Option<String> {
        let newline = self.pending.iter().position(|&b| b == b'\n');
        let end = match newline {
            Some(index) => index + 1,
            None if self.pending.len() >= self.capacity => self.capacity,
            None => return None,
        };
        let line: Vec<u8> = self.pending.drain(..end).collect();
        Some(String::from_utf8_lossy(&line).into_owned())
    }
}
