# 0004: Page text lives in plain `.txt` files

- Status: Accepted (narrowed by [0007](0007-app-without-guides.md): only titles, descriptions and the print note remain)
- Date: 2026-11-27

## Context

Each tool comes with a long guide: sections, tables, related links. If this text lived in Rust strings, every wording change would mean editing code.

## Decision

The text lives in `content/<page>.txt`. A small line-based format (`key = value` header, `@block` sections) is read by `crates/site/src/content.rs`. The format is described in [docs/content.md](../content.md).

## Consequences

- People can edit the copy without touching Rust.
- The format is small on purpose. A new kind of block needs a parser change.
- Navigation and brand text stay in `layout.rs`, because the shell needs them on every page.
