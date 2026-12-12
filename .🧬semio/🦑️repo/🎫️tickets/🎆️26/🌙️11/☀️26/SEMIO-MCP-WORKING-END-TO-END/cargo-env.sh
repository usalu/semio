#!/usr/bin/env bash
# usage: cargo-env.sh <package-dir-relative-to-modules> <cargo args...>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"
export RUSTUP_TOOLCHAIN=nightly-2026-07-20-aarch64-apple-darwin CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR="$T/🗑️generated/target" CARGO_BUILD_BUILD_DIR="$T/🗑️generated/target/b"
cd "$1" && shift && exec ~/.cargo/bin/cargo "$@"
