# 0006: The Rust toolchain lives inside the project

- Status: Accepted
- Date: 2026-11-27

## Context

This Mac has no Node. Homebrew's Rust has no `wasm32-unknown-unknown` standard library and no `rust-lld`. Installing tools system-wide was not allowed during the build.

## Decision

A rustup toolchain with the `wasm32` target is installed into `.toolchain/` (`RUSTUP_HOME` and `CARGO_HOME` point there). Both build scripts look for it first and fall back to the system `cargo`. `.toolchain/` is ignored by git.

## Consequences

- The build works the same way every time, with nothing installed outside the project.
- `.toolchain/` takes about 0.7 GB, and you update it yourself.
- On a machine without it, `build.sh` still produces the site from `prebuilt/planner.wasm`.
