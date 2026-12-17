#!/usr/bin/env bash
# 🔎 Runs the Seal part measurement in the scratch copy of the pack-record crate (🗑️generated/im12-s-ws) in the fast lane. Usage: im12-s-test.sh <log> [cargo test args]
root=/home/deck/semio; toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
log=$1; shift; cd "$(dirname "$0")/🗑️generated/im12-s-ws" || exit 1
CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" repo capacity run --memory=2000 -- "$toolchain/cargo" test --offline --jobs 2 "$@" > "$log" 2>&1
