#!/bin/sh
# 🧪️ Runs one store retained_clone test alone under a capacity grant; usage: name
cd "/Users/ueli/Documents/semio" || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
TC=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
exec timeout 600 repo capacity run --memory=2000 --cpu=2 --jobs=1 -- env RUSTC=$TC/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$TC/rustc CARGO_TARGET_DIR=$T/🗑️generated/rc-diag/target CARGO_BUILD_BUILD_DIR=$T/🗑️generated/rc-diag/build CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en $TC/cargo test -j 1 -p semio-os-store-tests-01 "$1" -- --exact --nocapture
