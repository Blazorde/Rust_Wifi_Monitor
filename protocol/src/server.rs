use crate::{Line, Request, Response, parse_line};

/// Device side of the protocol: turns one received line into the
/// response to send back, if any.
///
/// Log lines (anything without the frame prefix, such as keystrokes from
/// a serial terminal) get no answer. A frame that cannot be read gets a
/// short [`Response::FrameRejected`], whatever the input.
pub fn answer_line(
    line: &str,
    handler: impl FnOnce(&Request) -> Response,
) -> Option<Response> {
    match parse_line::<Request>(line) {
        Ok(Line::Message(request)) => Some(handler(&request)),
        Ok(Line::Log(_)) => None,
        Err(error) => Some(Response::FrameRejected {
            reason: error.short_reason().into(),
        }),
    }
}
