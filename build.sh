#!/bin/sh
# Builds the whole site with Rust:
#  1. the planner engine (crates/geom + crates/planner) compiled to WebAssembly
#  2. the static site generator (crates/site) that writes every page into dist/
set -e
cd "$(dirname "$0")"

CARGO=cargo
for c in .toolchain/rustup/toolchains/*/bin/cargo; do
  if [ -x "$c" ]; then
    CARGO="$PWD/$c"
    RUSTC="$(dirname "$CARGO")/rustc"
    RUSTUP_HOME="$PWD/.toolchain/rustup"
    CARGO_HOME="$PWD/.toolchain/cargo"
    export RUSTC RUSTUP_HOME CARGO_HOME
    break
  fi
done

if "$CARGO" build --quiet -p planner --release --target wasm32-unknown-unknown 2>/dev/null; then
  cp target/wasm32-unknown-unknown/release/planner.wasm prebuilt/planner.wasm
  echo "built planner.wasm"
else
  echo "no WebAssembly target in this Rust toolchain; using prebuilt/planner.wasm"
fi

"$CARGO" run --quiet --release -p site -- content static prebuilt/planner.wasm dist
