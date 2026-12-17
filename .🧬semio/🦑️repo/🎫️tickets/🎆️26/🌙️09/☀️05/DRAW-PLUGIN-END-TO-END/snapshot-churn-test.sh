#!/bin/sh
# 🧪️ Plain-rustc cargo test under a 1500 MB capacity grant; usage: crate filter
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust" || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
exec repo capacity run --memory=900 --cpu=2 --jobs=1 -- env RUSTC=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc CARGO_TARGET_DIR=$T/🗑️generated/priv-target CARGO_BUILD_BUILD_DIR=$T/🗑️generated/priv-build CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo test -j 2 -p "$1" "$2"
