# Decisions

Each file records one decision: what was chosen, why, and what it costs. They are numbered in order: `NNNN-short-title.md`.

To change an earlier decision, add a new record that says which one it replaces, and add a "Replaced by" line to the old one. Do not rewrite history.

| No. | Decision | Status |
| --- | --- | --- |
| [0001](0001-rust-engine-shared-by-site-and-wasm.md) | One Rust engine draws the tools at build time and in the browser | Accepted |
| [0002](0002-text-protocol-between-page-and-engine.md) | Page and engine talk in `key=value` lines and plain updates | Accepted |
| [0003](0003-no-dependencies-in-the-website-crates.md) | The website crates have no dependencies | Accepted |
| [0004](0004-content-in-plain-text-files.md) | Page text lives in plain `.txt` files | Accepted, narrowed by 0007 |
| [0005](0005-macos-app-with-tauri.md) | The macOS app is Tauri around the built site | Accepted, extended by 0008 |
| [0006](0006-project-local-toolchain.md) | The Rust toolchain lives inside the project | Accepted |
| [0007](0007-app-without-guides.md) | The site is the app, without guides or idea pages | Accepted |
| [0008](0008-windows-and-linux-releases-on-github.md) | Windows and Linux installers are built on GitHub | Accepted |

## Template

```markdown
# NNNN: Title

- Status: Proposed | Accepted | Replaced by NNNN
- Date: YYYY-MM-DD

## Context
What problem or constraint forced a choice.

## Decision
What we do.

## Consequences
What gets easier, what gets harder, what we gave up.
```
