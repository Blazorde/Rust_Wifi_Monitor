use wifi_audit_protocol::{
    DeviceInfo, FRAME_PREFIX, Line, MAX_LINE_LEN, ProtocolError, Request,
    Response, encode, parse_line,
};

const BOOT_LOG: &str = include_str!("fixtures/boot_log.txt");

fn sample_info() -> DeviceInfo {
    DeviceInfo {
        firmware_name: "wifi-audit-firmware".into(),
        firmware_version: "0.1.0".into(),
        protocol_version: 1,
        chip_model: "ESP32".into(),
        chip_revision: 301,
        cores: 2,
        mac: [36, 10, 196, 1, 2, 3],
    }
}

#[test]
fn request_round_trips() {
    let line = encode(&Request::GetDeviceInfo).unwrap();
    assert_eq!(line, r#"@WA {"v":1,"body":{"type":"get_device_info"}}"#);
    let parsed: Line<Request> = parse_line(&line).unwrap();
    assert_eq!(parsed, Line::Message(Request::GetDeviceInfo));
}

#[test]
fn response_round_trips() {
    let response = Response::DeviceInfo(sample_info());
    let line = encode(&response).unwrap();
    let parsed: Line<Response> = parse_line(&line).unwrap();
    assert_eq!(parsed, Line::Message(response));
}

#[test]
fn boot_log_yields_logs_then_one_device_info() {
    let lines: Vec<Line<Response>> =
        BOOT_LOG.lines().map(|l| parse_line(l).unwrap()).collect();
    let (last, logs) = lines.split_last().unwrap();
    assert!(logs.iter().all(|l| matches!(l, Line::Log(_))));
    let expected = Response::DeviceInfo(sample_info());
    assert_eq!(last, &Line::Message(expected));
}

#[test]
fn log_line_is_borrowed_without_line_ending() {
    let parsed: Line<Response> =
        parse_line("I (312) cpu_start: Pro cpu start user code\r\n").unwrap();
    assert_eq!(
        parsed,
        Line::Log("I (312) cpu_start: Pro cpu start user code")
    );
}

#[test]
fn frame_with_crlf_is_accepted() {
    let line = format!("{}\r\n", encode(&Request::GetDeviceInfo).unwrap());
    let parsed: Line<Request> = parse_line(&line).unwrap();
    assert_eq!(parsed, Line::Message(Request::GetDeviceInfo));
}

#[test]
fn newer_version_is_rejected_before_body_is_read() {
    let line = r#"@WA {"v":2,"body":{"type":"something_new"}}"#;
    let err = parse_line::<Response>(line).unwrap_err();
    assert!(matches!(
        err,
        ProtocolError::UnsupportedVersion { found: 2 }
    ));
}

#[test]
fn unknown_message_type_is_malformed() {
    let line = r#"@WA {"v":1,"body":{"type":"reboot"}}"#;
    let err = parse_line::<Request>(line).unwrap_err();
    assert!(matches!(err, ProtocolError::Malformed(_)));
}

#[test]
fn truncated_frame_is_malformed() {
    let line = r#"@WA {"v":1,"body":{"type":"get_dev"#;
    let err = parse_line::<Request>(line).unwrap_err();
    assert!(matches!(err, ProtocolError::Malformed(_)));
}

#[test]
fn oversized_frame_is_rejected() {
    let line = format!("{FRAME_PREFIX}{}", "x".repeat(MAX_LINE_LEN));
    let err = parse_line::<Request>(&line).unwrap_err();
    assert!(matches!(err, ProtocolError::LineTooLong { .. }));
}

#[test]
fn oversized_message_is_not_encoded() {
    let response = Response::Error {
        message: "x".repeat(MAX_LINE_LEN),
    };
    let err = encode(&response).unwrap_err();
    assert!(matches!(err, ProtocolError::LineTooLong { .. }));
}
