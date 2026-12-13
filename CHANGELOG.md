# Changelog

All notable changes to this project are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `wifi-audit-protocol` crate: protocol v1 framing (`@WA` JSON lines),
  `Request::GetDeviceInfo`, `Response::DeviceInfo`, `Response::Error` and
  `Response::FrameRejected`, `answer_line` for the device side,
  version check, 512-byte line limit, line buffer shared by both sides.
- `wifi-audit device info`: finds the board's USB serial port, sends the
  request, retries while the board boots (also after a garbled frame or
  a rejected request), and prints firmware, protocol,
  chip and MAC address. `--verbose` shows the device logs.
- Firmware: boots on ESP-IDF v5.5.5, logs its version, and answers
  `get_device_info` on UART0.
