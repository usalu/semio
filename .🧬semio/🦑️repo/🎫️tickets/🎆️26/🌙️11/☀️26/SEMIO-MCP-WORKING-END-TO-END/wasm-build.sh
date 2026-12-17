#!/bin/sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated'
export CARGO_BUILD_JOBS=2 CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS='-Z threads=1 -Z share-generics=yes -C link-arg=--max-memory=536870912 -C link-arg=-zstack-size=8388608'
export CARGO_TARGET_DIR="$ticket/wasm-target" CARGO_BUILD_BUILD_DIR="$ticket/wasm-build"
while :; do
  cargo build -q --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-note-component -p semio-hub-gis-component -p semio-hub-wfc-component -p semio-hub-stdio-text-component --lib --target wasm32-wasip2
  status=$?
  [ "$status" -eq 143 ] || exit "$status"
  printf '%s\n' 'Retrying terminated component build with existing artifacts.' >&2
done
