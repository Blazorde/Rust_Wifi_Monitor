use wifi_audit_protocol::{
    FRAME_PREFIX, LineBuffer, MAX_LINE_LEN, ProtocolError, Request, Response,
    answer_line, encode, parse_line,
};

/// Same capacity as the firmware: one maximal frame plus `\r\n`.
const DEVICE_CAPACITY: usize = MAX_LINE_LEN + 2;

fn pong(_: &Request) -> Response {
    Response::Error {
        message: "handled".into(),
    }
}

fn rejected(reason: &str) -> Response {
    Response::FrameRejected {
        reason: reason.into(),
    }
}

#[test]
fn request_reaches_the_handler() {
    let line = encode(&Request::GetDeviceInfo).unwrap();
    assert_eq!(
        answer_line(&line, pong),
        Some(pong(&Request::GetDeviceInfo))
    );
}

#[test]
fn log_line_gets_no_answer() {
    assert_eq!(answer_line("hello from a terminal\r\n", pong), None);
}

#[test]
fn hostile_frame_under_the_limit_gets_an_encodable_rejection() {
    let name = "x".repeat(450);
    let line = format!(r#"@WA {{"v":1,"body":{{"type":"{name}"}}}}"#);
    assert!(line.len() <= MAX_LINE_LEN);
    let answer = answer_line(&line, pong);
    assert_eq!(answer, Some(rejected("malformed frame")));
    assert!(encode(&answer.unwrap()).is_ok());
}

#[test]
fn newer_version_gets_a_rejection() {
    let line = r#"@WA {"v":2,"body":{"type":"get_device_info"}}"#;
    let answer = answer_line(line, pong);
    assert_eq!(answer, Some(rejected("unsupported protocol version")));
}

#[test]
fn version_beyond_u16_is_reported_as_a_version() {
    let line = r#"@WA {"v":70000,"body":{}}"#;
    let err = parse_line::<Request>(line).unwrap_err();
    assert!(matches!(
        err,
        ProtocolError::UnsupportedVersion { found: 70000 }
    ));
}

#[test]
fn non_numeric_version_is_malformed() {
    let err = parse_line::<Request>(r#"@WA {"v":"2","body":{}}"#).unwrap_err();
    assert!(matches!(err, ProtocolError::Malformed(_)));
}

fn padded_frame(total_len: usize) -> String {
    let head = format!(r#"{FRAME_PREFIX}{{"v":1,"pad":""#);
    let tail = r#"","body":{"type":"get_device_info"}}"#;
    let pad = "p".repeat(total_len - head.len() - tail.len());
    format!("{head}{pad}{tail}")
}

/// Mirrors the firmware loop: 64-byte reads, lines drained after each.
fn answers_through_device_buffer(frame: &str) -> Vec<Option<Response>> {
    let mut buffer = LineBuffer::new(DEVICE_CAPACITY);
    let bytes = format!("{frame}\r\n").into_bytes();
    let mut answers = Vec::new();
    for chunk in bytes.chunks(64) {
        buffer.push(chunk);
        while let Some(line) = buffer.next_line() {
            answers.push(answer_line(&line, pong));
        }
    }
    answers
}

#[test]
fn frame_of_exactly_512_bytes_is_served() {
    let frame = padded_frame(MAX_LINE_LEN);
    assert_eq!(frame.len(), MAX_LINE_LEN);
    let answers = answers_through_device_buffer(&frame);
    assert_eq!(answers, vec![Some(pong(&Request::GetDeviceInfo))]);
}

#[test]
fn frame_of_513_bytes_is_rejected_once() {
    let frame = padded_frame(MAX_LINE_LEN + 1);
    let answers = answers_through_device_buffer(&frame);
    assert_eq!(answers, vec![Some(rejected("line too long"))]);
}

#[test]
fn frame_past_buffer_capacity_is_rejected_and_its_tail_ignored() {
    let frame = padded_frame(700);
    let answers = answers_through_device_buffer(&frame);
    assert_eq!(answers, vec![Some(rejected("line too long")), None]);
}
