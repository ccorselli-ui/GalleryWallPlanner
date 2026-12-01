# 0008: Windows and Linux installers are built on GitHub

- Status: Accepted
- Date: 2026-12-01

## Context

The app should also run on Windows and Linux. A Tauri app for those systems cannot be built on the Mac that develops it: Windows needs the MSVC toolchain and WebView2, Linux needs WebKitGTK and its system libraries.

## Decision

`.github/workflows/release.yml` builds the app on GitHub's own Windows and Ubuntu machines when a version tag (`v1.2.3`) is pushed. It runs the engine tests, builds the site with `build.sh`, then the installers with the official Tauri action: `.msi` and NSIS `-setup.exe` for Windows, `.deb`, `.rpm` and `.AppImage` for Linux. They are attached to a draft release, which a person publishes by hand. The installer icons (`desktop/icons/*.png`, `icon.ico`) are made once from `icon.png` and checked in, so the build needs no icon tool.

The desktop code keeps one branch per system where systems differ: opening a printed sheet (`open`, `cmd /C start`, `xdg-open`) and the menu (the macOS app menu, or About in Help and Quit in File). The macOS build stays local in `desktop/build-mac.sh`.

## Amendment (2026-12-01)

The workflow also builds a universal macOS `.dmg` (Apple Silicon and Intel) on GitHub's macOS machine, so every release has all three systems from the same code. It is not signed by Apple; signing and notarizing need an Apple Developer ID and can be added to the workflow later.

## Consequences

- One codebase and one interface for all three systems.
- The Windows and Linux builds are only tested on GitHub's machines, not on this Mac. Each release should be tried on a real Windows and Linux machine before the draft is published.
- The installers are not code-signed. Windows SmartScreen warns on first start until the app is signed with a certificate.
- `cargo tauri build` would bundle on macOS too, but the Mac app is still put together by `build-mac.sh`, which signs it ad hoc.
