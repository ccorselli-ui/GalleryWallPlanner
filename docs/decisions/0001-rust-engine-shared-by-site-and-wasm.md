# 0001: One Rust engine draws the tools at build time and in the browser

- Status: Accepted
- Date: 2026-11-27

## Context

The planner had to be written in Rust. Every page should show a finished drawing before any script runs (for speed, for search engines, and so the page works if scripts fail). It must also update immediately when an input changes.
If there were two renderers, one on the server and one in the browser, they would slowly drift apart.

## Decision

All geometry, maths, SVG and tool HTML live in `crates/geom`. The site generator (`crates/site`) calls it to draw each tool's first state. `crates/planner` compiles the same crate to WebAssembly, so the browser calls the same code for every change. `static/app.js` stays a thin bridge.

## Consequences

- The first render and the later updates always match, because one code path makes both.
- The engine is tested in plain Rust (`cargo test -p geom`). No browser is needed.
- The engine returns HTML strings, so it knows the page's element ids and class names. Markup changes are Rust changes.
- A `wasm32` toolchain is needed to rebuild the engine. `prebuilt/planner.wasm` covers machines that do not have one.
