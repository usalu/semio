#!/usr/bin/env bash
root=/home/deck/semio; toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
log=$1; shift
CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" repo capacity run --memory=2000 -- "$toolchain/cargo" check --offline --locked --jobs 3 "$@" > "$log" 2>&1
