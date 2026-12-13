# ADR-0001: Cargo workspace for host crates, firmware built apart

**Date**: 2026-12-13
**Status**: accepted
**Deciders**: Jules

## Context

The project has three crates: `protocol` (shared types), `cli` (runs on the
computer) and `firmware` (runs on an ESP32, Xtensa). The host crates build
with stable Rust. The firmware needs the `esp` toolchain installed by
espup, the `xtensa-esp32-espidf` target, `build-std` and the ESP-IDF build
system. A Cargo workspace shares one toolchain, one target directory and
one set of profiles.

## Decision

The root `Cargo.toml` is a workspace with `protocol` and `cli`. `firmware`
is excluded from it and has its own `rust-toolchain.toml`,
`.cargo/config.toml` and `target/`. It depends on `protocol` by path.

## Alternatives Considered

### One workspace with all three crates
- **Pros**: one `cargo build` and one lockfile.
- **Cons**: the firmware's target, `build-std` and toolchain would apply to
  the CLI too, or need per-command overrides.
- **Why not**: every host command would have to fight the firmware config.

### Three separate repositories
- **Pros**: complete isolation.
- **Cons**: protocol changes need coordinated releases.
- **Why not**: the protocol must change in the same commit as both sides.

## Consequences

### Positive
- `cargo test --workspace` stays fast and runs on any machine.
- The CI checks the host crates without installing ESP-IDF.

### Negative
- Two lockfiles, and the firmware is built from `firmware/`.

### Risks
- `protocol` must keep compiling for both toolchains. It is `no_std` with
  `alloc`, and the firmware build checks it on every change.
