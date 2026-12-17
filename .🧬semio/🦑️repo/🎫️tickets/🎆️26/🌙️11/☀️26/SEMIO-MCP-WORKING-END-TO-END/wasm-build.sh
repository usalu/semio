#!/bin/sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated'
export CARGO_BUILD_JOBS=1 CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=s CARGO_PROFILE_DEV_CODEGEN_UNITS=16 CARGO_PROFILE_DEV_LTO=off
export RUSTFLAGS='-Z threads=1 -Z share-generics=yes -C link-arg=--max-memory=536870912 -C link-arg=-zstack-size=8388608'
export CARGO_TARGET_DIR="$ticket/wasm-target" CARGO_BUILD_BUILD_DIR="$ticket/wasm-build"
case "$1" in
  note|wfc|gis|stdio-text) package="semio-hub-$1-component" ;;
  batch) export RUSTC_WRAPPER="$PWD/$(dirname "$0")/component-rustc.sh" ;;
  *) printf '%s\n' 'Expected note, wfc, gis, stdio-text or batch.' >&2; exit 2 ;;
esac
while :; do
  if [ "$1" = batch ]; then
    cargo build --offline --keep-going -j 2 --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-note-component -p semio-hub-wfc-component -p semio-hub-stdio-text-component -p semio-hub-gis-component --lib --target wasm32-wasip2
  else
    cargo rustc -q --manifest-path '🌎️hub/Cargo.toml' -p "$package" --lib --target wasm32-wasip2 -- -C link-arg=--threads=1
  fi
  status=$?
  [ "$status" -eq 143 ] || exit "$status"
  printf '%s\n' 'Retrying terminated component build with existing artifacts.' >&2
done
