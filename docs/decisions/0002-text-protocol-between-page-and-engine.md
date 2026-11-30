# 0002: Page and engine talk in `key=value` lines and plain updates

- Status: Accepted
- Date: 2026-11-27

## Context

The WebAssembly module needs a way to talk to the page. `wasm-bindgen` would bring in dependencies and generated glue code. Both sides only need to exchange text.

## Decision

The request is `tool\n` followed by `key=value` lines. The reply is a list of updates separated by `\x1e`, each one `target\x1fpayload`. The target `id` replaces an element's HTML, `=id` sets an input value, and `!name` asks the browser to do something (download, copy, store). Memory is shared through two buffers (`input_buffer`, `call`, output pointer and length).

## Consequences

- There is no binding generator and no dependency. The bridge in `crates/planner` is about 40 lines.
- The page code is generic: it applies updates without knowing which tool sent them.
- The tests drive the engine through `handle(tool, input)`, exactly as the page does.
- Values are untyped strings. The engine must check every number itself (`Params::f` falls back to defaults).
