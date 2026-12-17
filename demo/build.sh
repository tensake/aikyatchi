#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
profile=release
flags=(--release)
if [[ "${1:-}" == "--debug" ]]; then
  profile=debug
  flags=()
  shift
fi
if (( $# )); then
  printf 'Usage: %s [--debug]\n' "$0" >&2
  exit 2
fi
if ! command -v "${WASM_BINDGEN:-wasm-bindgen}" >/dev/null; then
  printf 'Install wasm-bindgen-cli at the wasm-bindgen version in Cargo.lock.\n' >&2
  exit 1
fi

# Resolve relative CARGO_TARGET_DIR values before passing the WASM file to the CLI.
target_dir="$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
cargo build --locked --target wasm32-unknown-unknown -p aikyatchi-demo "${flags[@]}"

mkdir -p demo/dist
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir demo/dist \
  "$target_dir/wasm32-unknown-unknown/$profile/aikyatchi-demo.wasm"
cp demo/index.html demo/boot.js demo/demo.css demo/player-sample.webm assets/aikyatchi.css assets/aikyatchi.js demo/dist/
cp docs/images/aikyatchi.svg demo/dist/aikyatchi-logo.svg
mkdir -p demo/dist/music
cp demo/music/*.mp3 demo/dist/music/
