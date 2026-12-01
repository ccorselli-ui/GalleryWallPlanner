# 0005: The macOS app is Tauri around the built site

- Status: Accepted, extended by 0008 (Windows and Linux)
- Date: 2026-11-29

## Context

The person wanted a Mac app, not only a website. Rewriting the interface in a native toolkit would mean a second version of every tool to keep in step.

## Decision

`desktop/` is a Tauri 2 app that loads `../dist` into a native window, opening on `/layout-planner`. It adds only what a browser tab cannot do: a native menu (forwarded to `window.__pwpMenu`), a Save dialog, and opening printable sheets in the default browser. The page detects the app (`window.__TAURI__`), adds the class `in-app` and hides the web-only parts. `desktop/build-mac.sh` puts the `.app` together, signs it ad hoc, and makes a `.dmg`.

## Consequences

- The website and the app share one interface and one engine.
- `desktop/` is its own Cargo workspace, so Tauri never slows down or breaks the website build.
- The ad-hoc signature only runs on this Mac. To share the app, it needs a Developer ID signature and notarization.
- `desktop/target/` is large (about 1.7 GB).
