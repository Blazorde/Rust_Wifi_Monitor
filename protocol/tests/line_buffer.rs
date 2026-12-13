use wifi_audit_protocol::LineBuffer;

#[test]
fn line_split_across_chunks_is_rebuilt() {
    let mut buffer = LineBuffer::new(64);
    buffer.push(b"I (31) boot: ESP-");
    assert_eq!(buffer.next_line(), None);
    buffer.push(b"IDF v5.5.5\r\nI (3");
    let line = buffer.next_line();
    assert_eq!(line.as_deref(), Some("I (31) boot: ESP-IDF v5.5.5\r\n"));
    assert_eq!(buffer.next_line(), None);
}

#[test]
fn several_lines_in_one_chunk_come_out_in_order() {
    let mut buffer = LineBuffer::new(64);
    buffer.push(b"a\nb\n");
    assert_eq!(buffer.next_line().as_deref(), Some("a\n"));
    assert_eq!(buffer.next_line().as_deref(), Some("b\n"));
    assert_eq!(buffer.next_line(), None);
}

#[test]
fn endless_line_is_flushed_at_capacity() {
    let mut buffer = LineBuffer::new(16);
    buffer.push(&[b'x'; 20]);
    assert_eq!(buffer.next_line().map(|l| l.len()), Some(16));
    assert_eq!(buffer.next_line(), None);
    buffer.push(b"\n");
    assert_eq!(buffer.next_line().as_deref(), Some("xxxx\n"));
}

#[test]
fn invalid_utf8_is_replaced_not_dropped() {
    let mut buffer = LineBuffer::new(64);
    buffer.push(b"rst:\xff\n");
    assert_eq!(buffer.next_line().as_deref(), Some("rst:\u{fffd}\n"));
}
