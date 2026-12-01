<div align="center">

<img src="desktop/icons/128x128.png" width="96" alt="Picture Wall Planner icon">

# Picture Wall Planner

**Plan picture walls and staircase galleries to the millimetre, then print every nail position.**

Measure the wall and the frames, arrange them by hand or with Auto fit, and take a printed hanging guide to the wall.
Runs in the browser and as a desktop app for Windows, Linux and macOS. Written in Rust.

[Download](../../releases/latest) · [Features](#features) · [Screenshots](#screenshots) · [Build from source](#build-from-source) · [License](#license)

<img src="docs/screenshots/planner.png" alt="The layout planner: seven frames on a measured wall, a selected frame with its nail position, and the measuring tool showing 88.5 cm" width="100%">

</div>

## Features

**Plan in four steps:** Wall → Pictures → Layout → Hang.

- **Measured walls.** Set the wall size, add a photo of the real wall, and mark no-go zones such as windows, doors, sockets and furniture. You can also add guide lines and an upper limit.
- **Real frame sizes.** Pick from standard photo and A-series sizes, type your own, or drop in a folder of pictures and give each one its size later.
- **Auto fit.** Arranges the frames in grids, salon walls, rows, columns or clusters around obstacles, with even gaps. Press it again for the next arrangement.
- **Fill areas.** Split a wall into areas, for example one each side of a window. Each area gets its own frames and its own fit. *Fit all* moves frames that don't fit into an area with room.
- **Staircases.** Set the rise, run and number of steps, add up to three walls with left or right turns, and a handrail. Frames can follow the stair pitch, or you can place them freely and keep them clear of the steps and the rail.
- **Measuring tool.** Drag between two points on the wall to measure. The ends snap to frames, zones and edges.
- **Every nail position.** Enter one hook or a pair per frame. Every mark is measured from the corner you choose. On a stair that turns, each wall is measured from its own end, and the rulers follow.
- **Printouts for the wall.**
  - **Hanging guide:** a readiness check, a tool list, shared level lines, the hanging order, and one card per frame with its marks.
  - **Install sheet:** every mark in one table.
  - **Paper templates:** each frame at full size.
- **Templates.** Five arrangements with measurements, scaled to your wall.
- **Private.** Everything stays on your device: no account, no upload. Projects save as files, with several walls per project.

## Screenshots

| | |
| --- | --- |
| <img src="docs/screenshots/staircase.png" alt="Staircase with a left turn, two segments and a handrail; the ruler counts from the right end of each wall"> | <img src="docs/screenshots/hang-step.png" alt="The Hang step: layout check, printouts and the marks list"> |
| **Staircase** with a left turn, two segments and a handrail. The ruler counts from the right end of each wall. | **Hang step:** the layout check, the printouts, and every mark in hanging order. |
| <img src="docs/screenshots/hanging-guide.png" alt="Printed hanging guide: readiness, key numbers, wall drawing, tools and level lines"> | <img src="docs/screenshots/hanging-guide-cards.png" alt="Hanging guide frame cards with nail marks and checks"> |
| **Hanging guide:** what to check and have at hand, where to measure from, and the hanging order. | **One card per frame:** hooks on the back, nail marks, and gaps to check once it hangs. |
| <img src="docs/screenshots/install-sheet.png" alt="Install sheet for a left-turning staircase, measured from the bottom-right of each wall"> | <img src="docs/screenshots/templates.png" alt="The five arrangement templates with measurements"> |
| **Install sheet:** every mark in one table. This stair turns left, so each wall is measured from its bottom-right corner. | **Templates:** dimensioned arrangements that open in the planner. |

## Download

Get the installer for your system from the [latest release](../../releases/latest).

| System | File | Notes |
| --- | --- | --- |
| Windows 10 / 11 | `.msi` or `-setup.exe` | Not code-signed yet. SmartScreen may ask once: choose *More info* → *Run anyway*. |
| Linux | `.deb`, `.rpm` or `.AppImage` | Ubuntu 22.04+, Debian 12+, Fedora 36+ and similar. For the AppImage, make it executable, then run it. |
| macOS 11+ (Apple Silicon and Intel) | `.dmg` | Not signed by Apple yet, so macOS blocks it at first. After dragging the app to Applications, run once in Terminal: `xattr -dr com.apple.quarantine "/Applications/Picture Wall Planner.app"` |

## Build from source

You need Rust with the WebAssembly target. No Node or npm is needed.

```sh
rustup target add wasm32-unknown-unknown
sh build.sh                         # engine → WebAssembly, then every page → dist/
cargo test -p geom                  # engine tests
python3 -m http.server -d dist      # then open http://localhost:8000
```

Serve `dist/` from a web server. Opening the HTML files straight from disk doesn't work, because browsers won't load WebAssembly from a `file://` address.

**Desktop app:**

```sh
sh desktop/build-mac.sh             # macOS: desktop/out/Picture Wall Planner.app and a .dmg
```

On Windows and Linux, install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), run `sh build.sh`, then `cargo tauri build` in `desktop/`. Release installers are built on GitHub; see [Releasing](docs/releasing.md).

## How it works

```mermaid
flowchart LR
  geom["crates/geom<br/>engine"] --> site["crates/site<br/>page generator"]
  geom --> wasm["crates/planner<br/>WebAssembly"]
  site --> dist["dist/"]
  wasm --> dist
  dist --> browser["Browser"]
  dist --> app["Desktop app<br/>(Tauri)"]
```

One Rust engine (`crates/geom`) does all the geometry, Auto fit and drawing. The page generator uses it to write every page in its first state. In the browser, the same engine runs as WebAssembly, and `static/app.js` just forwards events to it and applies the updates it sends back. The desktop app shows the same pages in a native window and adds a Save dialog, native menus and printing through the default browser. The engine and the generator use only the Rust standard library.

| Path | What it is |
| --- | --- |
| [`crates/geom/`](crates/geom/) | The engine: plan model, Auto fit, staircase geometry, canvas, hanging guide and sheets |
| [`crates/planner/`](crates/planner/) | Thin WebAssembly wrapper around the engine |
| [`crates/site/`](crates/site/) | Static site generator that writes `dist/` |
| [`content/`](content/) | Page titles and descriptions as plain text |
| [`static/`](static/) | `app.js`, `style.css` and fonts |
| [`desktop/`](desktop/) | The Tauri desktop app (its own Cargo workspace) |
| [`prebuilt/planner.wasm`](prebuilt/) | Last engine build, used when no WebAssembly target is installed |
| [`docs/`](docs/) | Architecture, building, releasing, decisions and standards |

More detail: [Architecture](docs/architecture.md) · [Building](docs/building.md) · [Releasing](docs/releasing.md) · [Decisions](docs/decisions/) · [Code standard](docs/standards/code.md) · [Testing](docs/standards/testing.md)

## Contributing

1. Put changes to maths, geometry and drawing in `crates/geom`. `static/app.js` only forwards events.
2. Run `cargo test -p geom` and `sh build.sh`, then check the page in a browser.
3. If you change how the project is built or structured, add a decision record in `docs/decisions/`.

[AGENTS.md](AGENTS.md) has the full rules, and they apply to people as well as coding agents.

This planner was built from what a visitor can see of a reference site. No code, CSS or HTML was copied; see [docs/standards/clean-room.md](docs/standards/clean-room.md).

## License

Picture Wall Planner is free software under the [GNU Affero General Public License v3.0](LICENSE).
You may use, study, change and share it. If you distribute it, or run a changed version as a service others use over a network, you must make the source code of your version available under the same license.
