# ADR-0002: Protocol v1 as prefixed JSON lines on the log UART

**Date**: 2026-12-13
**Status**: accepted
**Deciders**: Jules

## Context

The ESP32 board exposes one USB serial port, UART0, which also prints the
ESP-IDF boot and log output. The CLI needs to exchange requests and
responses over that port and keep the logs readable. Throughput needs are
low for now (device info, scan results).

## Decision

Each message is one line: `@WA ` followed by `{"v":<version>,"body":...}`,
serialized with serde. Lines without the prefix are logs. The version is
checked before the body is decoded. Details in `docs/protocol.md`.

## Alternatives Considered

### Binary frames (postcard and COBS)
- **Pros**: compact, the usual choice in embedded Rust.
- **Cons**: unreadable in a serial monitor, needs its own resynchronization
  logic next to text logs.
- **Why not**: readability matters more than size while learning and
  debugging. A later version can switch, since every frame carries `v`.

### A second UART for the protocol
- **Pros**: no mixing with logs.
- **Cons**: needs a USB-serial adapter and wiring.
- **Why not**: the hardware is a bare devkit with one USB port.

## Consequences

### Positive
- Frames can be read and typed by hand in any serial monitor.
- The same `encode` and `parse_line` functions run on both sides.

### Negative
- JSON is larger and slower to parse than a binary format.
- A log line printed by another task in the middle of a frame would break
  that frame; the CLI then reports a malformed frame.

### Risks
- Continuous monitoring may need more bandwidth than JSON allows. Measure
  before changing the format.
