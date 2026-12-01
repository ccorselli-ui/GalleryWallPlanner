# Architecture

One Rust engine draws every tool. Two programs use it:

```mermaid
flowchart LR
  content["content/*.txt"] --> site
  geom["crates/geom<br/>(engine)"] --> site["crates/site<br/>(generator)"]
  geom --> planner["crates/planner<br/>(wasm32 cdylib)"]
  site --> dist["dist/<br/>HTML pages"]
  planner --> wasm["dist/planner.wasm"]
  static["static/<br/>app.js, style.css, fonts"] --> dist
  dist --> browser["Browser"]
  dist --> desktop["desktop/<br/>Tauri desktop app<br/>macOS · Windows · Linux"]
```

1. **At build time**, `crates/site` calls the engine to draw the first state of each tool. Every page arrives as finished HTML, so it renders before any script runs.
2. **In the browser**, `static/app.js` loads `planner.wasm`. When an input changes or a button is pressed, it sends the tool's state to the same engine and applies the updates that come back.

Because one code path draws both states, the page before and after the first interaction always matches.

## The engine protocol

Defined in [`crates/geom/src/lib.rs`](../crates/geom/src/lib.rs).

```
handle(tool, input) -> updates
```

- `tool` is `plan` (the layout planner and the staircase) or `tpl` (templates).
- `input` is `key=value` lines. Numbers accept `,` or `.` as the decimal mark. A missing or bad value uses the default.
- The reply is a list of updates. They are separated by `\x1e` (record separator), and each one is `target\x1fpayload` (`\x1f` is the unit separator):

| Target | Meaning |
| --- | --- |
| `id` | Replace the inner HTML of element `id` |
| `=id` | Set the value of input `id` |
| `!name` | A browser action (download, copy, store, …) |

`crates/planner` shares memory through two buffers. The page writes `tool\n` plus the input into the input buffer (`input_buffer(len)`), then calls `call`, then reads the reply from the output buffer.

## Engine modules (`crates/geom/src`)

| Module | Job |
| --- | --- |
| `plan.rs` | The layout planner model: wall, frames, hardware, keep-clear zones, commands, project files |
| `planview.rs` | The planner's canvas, inspector and lists as SVG and HTML |
| `hangguide.rs` | The printable hanging guide behind Prepare to hang: readiness, wall drawing, level lines, hanging order, one card per frame |
| `planstair.rs` | The planner's staircase scene: flights, turns, handrail, guide lines |
| `autofit.rs` | Constrained Auto fit. It builds candidate layouts, scores them, and picks the best one that fits |
| `tpl.rs` | The five templates on a 96 × 60 in wall |
| `svg.rs` | Scaled wall drawings with tape-measure rulers |
| `fmt.rs` | Number formatting: inches to the nearest 1/16, and cm |
| `json.rs` | A minimal JSON reader for project files |

Units: inside the engine everything is in **inches**. Centimetres are converted at the edges (`fmt::CM`).

## The generator (`crates/site/src`)

| Module | Job |
| --- | --- |
| `main.rs` | Lists the pages and writes them to `dist/`, plus `404.html`. The build stops if an internal link points at a page that does not exist |
| `appshell.rs` | The application shell: top bar, tool rail, side panels, status bar |
| `tools.rs` | The tool panels (planner, staircase, templates), drawn with the engine |
| `layout.rs` | Brand name and logo |
| `content.rs` | The parser for `content/*.txt` |

## The page (`static/app.js`)

`static/app.js` has no build step and no framework. It handles the panels, the theme and remembered UI state (`localStorage`). It forwards each event to the engine.

## The desktop app (`desktop/`)

A Tauri 2 app shows `dist/` in a native window and opens `/layout-planner`. It adds:

- a native menu (the app menu on macOS; File, Edit, Arrange, View, Window and Help on all three systems). Each menu item calls `window.__pwpMenu(id)` with ids such as `plan:<cmd>`, `ui:<x>`, `zoom:<x>` and `go:<path>`
- a real Save dialog (`save_file`) and opening printable sheets in the default browser (`open_sheet`)
- an `in-app` class on the page, which hides the web-only parts (page menu bar, links to pages outside the app)
- a self-test that runs when `PWP_SELFTEST` names a report file
