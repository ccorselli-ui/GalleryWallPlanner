# Picture Wall Planner

Picture Wall Planner works out where pictures go on a wall. You measure the wall and the frames, and it gives every nail position.
It runs as a static website and as a macOS app. Everything is written in Rust.

It has four tools:

| Tool | Page | What it does |
| --- | --- | --- |
| Layout planner | `/layout-planner` | Puts frames on a measured wall. You can drag them, lock them, use Auto fit, add a wall photo, and print the nail marks. |
| Staircase | `/staircase` (also `/`) | Plans level frames up a staircase. It uses the rise and run, up to three wall segments and an optional handrail. |
| Hanging calculator | `/hanging-calculator` | Hangs one centred row of equal frames. |
| Templates | `/templates` | Five arrangements with measurements, scaled to your wall. |

## What lives in this folder

| Path | What it is |
| --- | --- |
| [`crates/geom/`](crates/geom/) | The planner engine: geometry, Auto fit, and the SVG and HTML for every tool. |
| [`crates/planner/`](crates/planner/) | A thin WebAssembly wrapper around `geom`, which the browser loads. |
| [`crates/site/`](crates/site/) | The static site generator. It writes every page into `dist/`. |
| [`content/`](content/) | The page text, in plain `.txt` files. See [docs/content.md](docs/content.md). |
| [`static/`](static/) | `app.js`, `style.css` and fonts. These are copied into `dist/` as they are. |
| [`prebuilt/planner.wasm`](prebuilt/) | The last engine build. It is used when the toolchain has no WebAssembly target. |
| [`desktop/`](desktop/) | The macOS app. It is built with Tauri and shows the same pages in a native window. |
| [`tools/imgcrop/`](tools/imgcrop/) | A small developer tool that crops a PNG. |
| [`docs/`](docs/) | Architecture, building, decisions and standards. |
| [`AGENTS.md`](AGENTS.md) | Rules for coding agents that work in this folder. |

Build output (`dist/`, `target/`, `desktop/target/`, `desktop/out/`) and the local toolchain (`.toolchain/`) are not source files. The build makes them again.

## Quick start

```sh
sh build.sh                    # engine -> WebAssembly, then every page -> dist/
cargo test -p geom             # engine tests
sh desktop/build-mac.sh        # macOS app -> desktop/out/Picture Wall Planner.app + .dmg
```

To try the site, serve `dist/` with any static file server, for example `python3 -m http.server -d dist`.
Opening the HTML files straight from disk does not work, because the browser will not load the WebAssembly file from a `file://` address.
See [docs/building.md](docs/building.md) for the toolchain setup.

## The most important documents

- [Architecture](docs/architecture.md): how the engine, the generator, the page and the app fit together.
- [Building](docs/building.md): the toolchain, the build scripts and where the output goes.
- [Content format](docs/content.md): how to edit the page text.
- [Decisions](docs/decisions/): why the project is built this way.
- Standards: [clean room](docs/standards/clean-room.md), [code](docs/standards/code.md), [testing](docs/standards/testing.md).

## How a change is made (short version)

1. Change the engine in `crates/geom`. The page stays a thin bridge.
2. Run `cargo test -p geom` and `sh build.sh`, then check the page in a browser.
3. If the change affects the app, run `sh desktop/build-mac.sh` and open the app.
4. If the change alters how the project is built or structured, add a decision record in `docs/decisions/`.

## Glossary

| Term | Meaning |
| --- | --- |
| Engine | `crates/geom`. It does all the maths and drawing. The generator and the WebAssembly module both use it. |
| Tool id | The engine's name for a tool: `plan`, `stair`, `hang` or `tpl`. |
| Update | One change the engine sends back to the page: new HTML for an element, a new input value, or an action. |
| Datum | The bottom-left corner of the wall. Every position in the planner is measured from it. |
| Keep-clear zone | An area such as a switch, a door or furniture that frames must not cover. |
| Auto fit | Arranges every unlocked frame in one tidy layout. Press it again for the next option. |
| Fill area | A part of the wall with its own frames and its own Auto fit, which fills it. A locked area keeps its frames in place. |
| Segment | A fill area that covers part of a staircase flight. Segments are numbered from the end where the plan starts (bottom or top). |
| Hooks | Where a frame hangs: none yet, one centred hook, or a mirrored pair. Set by "down from the top" and "in from each side". Only the position counts, not the hanger type. |
| Climb coordinate | On a staircase, the distance along the stairs from where they start (`u`). |
| Reading page | A page that only has text, such as `/ideas` or a placeholder guide. |
