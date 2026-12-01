# 0003: The website crates have no dependencies

- Status: Accepted
- Date: 2026-11-27

## Context

The engine runs in the browser, so every crate it pulls in makes the download bigger. The build also has to work offline, with only a minimal toolchain.

## Decision

`geom`, `planner` and `site` use only the Rust standard library. Small needs are written in the project: a JSON reader for project files (`json.rs`), number formatting (`fmt.rs`) and the content parser (`content.rs`). `desktop/` is a separate workspace, so its dependencies (Tauri, `rfd`) never reach the website build. (A second one, `tools/imgcrop/`, was removed on 2026-12-01.)

## Consequences

- `planner.wasm` stays small, and the website builds without network access once the toolchain is installed.
- Parsing and formatting code is ours to maintain and test.
- To add a dependency to these crates, write a new decision record first.
