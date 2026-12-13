# WIFI-AUDIT

Passive Wi-Fi audit tool in Rust. An ESP32 board listens to the radio and a
command line tool on your computer drives it over USB.

It is meant for learning and for auditing networks you are allowed to
audit. It does not crack passwords or attack networks.

Status: early. The CLI can identify the board and read its firmware
version. Wi-Fi scanning comes next (see [ROADMAP.md](ROADMAP.md)).

## Layout

| Path | What it is |
|---|---|
| `protocol/` | Messages shared by both sides, `no_std` ([docs/protocol.md](docs/protocol.md)) |
| `cli/` | `wifi-audit`, the command line tool (stable Rust) |
| `firmware/` | Firmware for the ESP32-WROOM (Xtensa, ESP-IDF, `esp` toolchain) |
| `docs/adr/` | Architecture decisions |

## Requirements

- Rust stable (rustup).
- For the firmware: [espup](https://github.com/esp-rs/espup) with the
  `esp32` target, [espflash](https://github.com/esp-rs/espflash) and
  [ldproxy](https://crates.io/crates/ldproxy):

```bash
cargo install espup espflash ldproxy --locked
espup install --targets esp32 --std
```

espup writes `~/export-esp.sh`; source it in each terminal that builds the
firmware. The first firmware build downloads ESP-IDF v5.5.5 (about 1 GB).

- An ESP32-WROOM dev board (classic ESP32, not C3 or S3) and a USB data
  cable.

## Build and flash the firmware

```bash
cd firmware
cargo build --release
espflash flash --monitor target/xtensa-esp32-espidf/release/wifi-audit-firmware
```

Check the chip first with `espflash board-info` if you are unsure of the
variant.

## Use the CLI

```bash
cargo run -p wifi-audit -- device info
```

The output looks like this (values depend on the board):

```text
Firmware     wifi-audit-firmware 0.1.0
Protocole    v1
Puce         ESP32 v3.1, 2 cœur(s)
Adresse MAC  24:0A:C4:01:02:03
Port         /dev/cu.usbserial-0001
```

The port is detected when exactly one USB serial device is plugged in.
Otherwise pass `--port`. Other options: `--baud`, `--timeout` (seconds),
`--verbose` (show the board's logs). The CLI output is in French.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

These cover `protocol` and `cli`. The firmware is checked from `firmware/`
with `cargo build --release` and `cargo clippy --release`.

## License

MIT, see [LICENSE](LICENSE).
