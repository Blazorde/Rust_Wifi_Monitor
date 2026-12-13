# Roadmap

One feature at a time, each tested before the next one starts.

## Done

- Device identification: `wifi-audit device info` (protocol v1). Hardware
  test still pending.

## Next

1. Hardware check of device info on the ESP32-WROOM board.
2. CI on GitHub Actions for `protocol` and `cli` (fmt, clippy, tests).
3. Wi-Fi scan: SSID, BSSID, RSSI, channel, announced security, sorting.
4. `wifi list` and `wifi details <BSSID>` from the last scan.
5. Channel analysis.

## Later

- Monitoring: periodic scans, RSSI history, statistics, appearance and
  disappearance of networks.
- Security analysis: WPA, WPA2 and WPA3 classification, open networks,
  weak configurations, audit reports.
- `device status`, `logs`, `export`.
- TUI with Ratatui: network table, RSSI, events, device state.

## Out of scope

Password cracking, deauthentication, and any attack on networks the user
is not allowed to audit.
