# Building

## Toolchain

Any Rust toolchain with the `wasm32-unknown-unknown` target builds the project; with rustup: `rustup target add wasm32-unknown-unknown`. No Node or npm is needed.

The development Mac uses Homebrew's Rust, which has no `wasm32` target, so the project can also keep its own rustup toolchain in `.toolchain/`, which git ignores. To set it up (once), from the project folder:

```sh
RUSTUP_HOME=.toolchain/rustup CARGO_HOME=.toolchain/cargo \
  rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown
```

Both build scripts look for `.toolchain/` first and use the system `cargo` only when it is missing.
To run `cargo` yourself with the local toolchain:

```sh
export RUSTUP_HOME="$PWD/.toolchain/rustup" CARGO_HOME="$PWD/.toolchain/cargo"
BIN=$(ls -d "$PWD"/.toolchain/rustup/toolchains/*/bin | head -1)
"$BIN/cargo" test -p geom
```

## Website: `build.sh`

1. Builds `crates/planner` for `wasm32-unknown-unknown` (release, `opt-level = "s"`, LTO) and copies the result to `prebuilt/planner.wasm`.
   If there is no WebAssembly target, it skips this step and uses the existing `prebuilt/planner.wasm`.
2. Runs the generator: `site content static prebuilt/planner.wasm dist`. This empties `dist/`, copies `static/`, and writes every page as `<path>/index.html`, plus `404.html` and `favicon.svg`.

## Desktop app

The app is the same on all three systems: Tauri 2 around `dist/` (see [decision 0005](decisions/0005-macos-app-with-tauri.md)).

- **Windows and Linux:** built on GitHub by `.github/workflows/release.yml`; see [Releasing](releasing.md). To build one yourself on that system, install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and the Tauri CLI (`cargo install tauri-cli --version "^2"`), run `sh build.sh`, then `cargo tauri build` in `desktop/`. The installers land in `desktop/target/release/bundle/`.
- **macOS:** built on the Mac with `desktop/build-mac.sh`, below.

### macOS app: `desktop/build-mac.sh`

1. Runs `../build.sh`.
2. Builds the Tauri app (release). The first build takes a while.
3. Puts together `desktop/out/Picture Wall Planner.app`: icon set, `Info.plist`, and an ad-hoc signature (`codesign -s -`). The app runs on this Mac without a developer account.
4. Makes `desktop/out/Picture-Wall-Planner.dmg`.

To share the app with other Macs, it must be signed with a Developer ID and notarized. This is not set up yet.

## Tests

```sh
cargo test -p geom                         # Auto fit scenarios and engine checks
cargo test -p geom --test autofit_print -- --nocapture   # prints arrangements as ASCII to look at
```

## Cleaning up

All build output can be deleted and built again:

| Path | Size (approx.) | Made by |
| --- | --- | --- |
| `target/` | 0.3 GB | `build.sh` |
| `desktop/target/` | 1.7 GB | `desktop/build-mac.sh` |
| `dist/`, `desktop/out/` | small | the build scripts |

The next build after a cleanup is slow, because the Tauri dependencies are compiled from scratch.
