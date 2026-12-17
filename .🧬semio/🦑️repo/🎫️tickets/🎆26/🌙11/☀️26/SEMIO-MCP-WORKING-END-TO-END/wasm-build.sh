#!/bin/sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆26/🌙11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated'
export CARGO_BUILD_JOBS=1 CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER=
export CARGO_TARGET_DIR="$ticket/wasm-target" CARGO_BUILD_BUILD_DIR="$ticket/wasm-build"
while :; do
  cargo build -q --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-note-component -p semio-hub-gis-component --lib --target wasm32-wasip2 --offline
  status=$?
  [ "$status" -eq 143 ] || exit "$status"
  printf '%s\n' 'Retrying terminated component build with existing artifacts.' >&2
done
