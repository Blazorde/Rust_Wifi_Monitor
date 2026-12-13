# ADR-0003: Unsafe ESP-IDF calls confined to one firmware module

**Date**: 2026-12-13
**Status**: accepted
**Deciders**: Jules

## Context

The project forbids `unsafe` by default. The device info message needs the
chip model, revision, core count and factory MAC address. esp-idf-svc
0.54 has no safe wrapper for `esp_chip_info` or
`esp_efuse_mac_get_default`, so they can only be called through the raw
`esp-idf-sys` bindings.

## Decision

`unsafe_code` is `forbid` in `protocol` and `cli`, and `deny` in
`firmware`. Only `firmware/src/chip.rs` allows it, with a stated reason.
Each `unsafe` block has a `// SAFETY:` line, and every ESP-IDF status code
is checked right after the call.

## Alternatives Considered

### Leave chip details out of device info
- **Pros**: no `unsafe` at all.
- **Cons**: the CLI cannot confirm which chip it talks to.
- **Why not**: identifying the device is the point of the first feature.

### Read the MAC through the Wi-Fi driver
- **Pros**: `EspWifi::get_mac` is safe.
- **Cons**: starts the Wi-Fi stack just to answer an identity request.
- **Why not**: too heavy for this, and the chip info still needs FFI.

## Consequences

### Positive
- `unsafe` stays in one small file that is easy to review.

### Negative
- That module depends on bindgen names from `esp-idf-sys`, which can
  change between versions.

### Risks
- A wrong pointer or size would corrupt memory. Both calls take buffers
  owned by the calling function, with the sizes ESP-IDF documents.
