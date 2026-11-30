# 0003: The website crates have no dependencies

- Status: Accepted
- Date: 2026-11-27

## Context

The engine runs in the browser, so every crate it pulls in makes the download bigger. The build also has to work offline, with only a minimal toolchain.

## Decision

`geom`, `planner` and `site` use only the Rust standard library. Small needs are written in the project: a JSON reader for project files (`json.rs`), number formatting (`fmt.rs`) and the content parser (`content.rs`). `desktop/` and `tools/imgcrop/` are separate workspaces, so their dependencies (Tauri, `rfd`, `png`) never reach the website build.

## Consequences

- `planner.wasm` stays small, and the website builds without network access once the toolchain is installed.
- Parsing and formatting code is ours to maintain and test.
- To add a dependency to these crates, write a new decision record first.
