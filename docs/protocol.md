# Serial protocol

The CLI and the firmware talk over the board's USB serial port (UART0,
115200 baud, 8N1). The same port also carries the ESP-IDF boot and log
output, so the protocol is line based and every protocol line is marked.

Source of truth: the `wifi-audit-protocol` crate (`protocol/`). Both sides
link it, so the message types cannot drift apart.

## Framing

- One message per line, ended by `\n` (a trailing `\r` is ignored).
- A protocol line starts with the prefix `@WA ` (four bytes, with the space).
- Any other line is a log line. The CLI shows it with `--verbose`; the
  firmware ignores it.
- A line is at most 512 bytes, prefix included, newline excluded. Longer
  frames are rejected on both sides.
- After the prefix comes one JSON object:

```text
@WA {"v":1,"body":{"type":"get_device_info"}}
```

`v` is the protocol version. `body` is the message, tagged by `type` in
`snake_case`.

## Versioning

The current version is **1** (`PROTOCOL_VERSION`). A receiver reads `v`
before anything else and rejects a frame whose version differs from its
own, with an error that names both versions. Any change that an older peer
could not read (a renamed field, a new required field, a removed message)
bumps the version and gets a line in this file.

## Messages, version 1

### Requests (CLI to device)

| `type` | Fields | Answer |
|---|---|---|
| `get_device_info` | none | `device_info` |

### Responses (device to CLI)

| `type` | Fields |
|---|---|
| `device_info` | `firmware_name` (string), `firmware_version` (string), `protocol_version` (integer), `chip_model` (string, `ESP32`), `chip_revision` (integer, `major * 100 + minor`), `cores` (integer), `mac` (array of 6 integers) |
| `error` | `message` (string): the request was read but could not be served |
| `frame_rejected` | `reason` (string, one of `malformed frame`, `line too long`, `unsupported protocol version`): the device could not read the frame |

Example exchange:

```text
-> @WA {"v":1,"body":{"type":"get_device_info"}}
<- @WA {"v":1,"body":{"type":"device_info","firmware_name":"wifi-audit-firmware","firmware_version":"0.1.0","protocol_version":1,"chip_model":"ESP32","chip_revision":301,"cores":2,"mac":[36,10,196,1,2,3]}}
```

The device answers a frame it cannot read with `frame_rejected` and a short
fixed reason, never with the offending input, so the answer always fits in
one line. It does not answer lines without the prefix.

## Timing

Opening the port may reset the board through the DTR/RTS auto-reset
circuit, so the first request can arrive while the firmware is still
booting. The CLI sends the request again every second until it gets an
answer or its timeout (5 s by default, `--timeout`) runs out. Requests have
no side effects, so a repeated request is harmless.

While waiting, the CLI does not give up on a garbled `@WA` line or a
`frame_rejected` answer: bytes are often lost while the board boots. It
logs them (visible with `--verbose`) and keeps sending. Only a frame with
another protocol version stops the exchange at once. If the timeout runs
out after such a problem, the error names the last one.

## Known limits

- ESP-IDF logs and protocol frames share UART0. Today only the task that
  answers requests writes logs, and it never logs while sending a frame.
  Once other tasks log (the Wi-Fi stack, for instance), a log line could
  land inside a frame; the CLI would then see a garbled frame and retry.
- Not yet measured on hardware: boot time after the port reset, and the
  UART receive buffer under a burst of requests.
