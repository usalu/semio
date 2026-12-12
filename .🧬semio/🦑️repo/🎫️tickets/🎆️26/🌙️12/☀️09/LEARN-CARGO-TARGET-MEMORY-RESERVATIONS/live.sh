#!/usr/bin/env bash
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
export CARGO_TARGET_DIR="$generated/target"
export CARGO_BUILD_BUILD_DIR="$generated/build"
cargo="${SEMIO_PROBE_CARGO:-cargo}"
if [[ "$cargo" == /* ]]; then
    export RUSTC="$(dirname "$cargo")/rustc"
    export RUSTC_WRAPPER=
    export RUSTC_WORKSPACE_WRAPPER=
fi
run() {
    repo capacity run "--memory=$1" -- "$cargo" test --locked --offline --manifest-path "$ticket/probe/Cargo.toml" -p semio-host-memory-live-probe --lib -- --nocapture
}
run 4096
repo capacity status --json > "$generated/after-first.json"
run 4096
repo capacity status --json > "$generated/after-second.json"
