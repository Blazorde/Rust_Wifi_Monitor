use crate::PROTOCOL_VERSION;

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("line is {len} bytes, the limit is {max}")]
    LineTooLong { len: usize, max: usize },

    #[error(
        "peer speaks protocol v{found}, this side speaks v{PROTOCOL_VERSION}"
    )]
    UnsupportedVersion { found: u64 },

    #[error("malformed frame: {0}")]
    Malformed(#[from] serde_json::Error),
}

impl ProtocolError {
    /// Short, fixed-size description to send back to the peer. The
    /// serde message of `Malformed` can quote the whole input line,
    /// which could then be too long to encode.
    #[must_use]
    pub fn short_reason(&self) -> &'static str {
        match self {
            Self::LineTooLong { .. } => "line too long",
            Self::UnsupportedVersion { .. } => "unsupported protocol version",
            Self::Malformed(_) => "malformed frame",
        }
    }
}
