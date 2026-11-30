# Building

## Toolchain

This Mac has no Node, and Homebrew's Rust has no `wasm32` target. So the project keeps its own rustup toolchain in `.toolchain/`, which git ignores. To set it up (once):

```sh
cd app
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

`package.json` only exists so that `npm run build` works on machines that have Node. It calls `build.sh`.

## macOS app: `desktop/build-mac.sh`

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
