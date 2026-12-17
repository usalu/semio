#!/bin/sh
# 🧪️ Runs store retained_clone tests under a capacity grant with a private target; usage: log-name test-args...
cd "/Users/ueli/Documents/semio" || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
TC=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
MEM=${RC_MEM:-1800}
exec repo capacity run --memory=$MEM --cpu=2 --jobs=1 -- timeout 3000 env RUSTC=$TC/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$TC/rustc CARGO_TARGET_DIR=$T/🗑️generated/o1/target CARGO_BUILD_BUILD_DIR=$T/🗑️generated/o1/build CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en $TC/cargo test -j 2 -p "${RC_PKG:-semio-os-store-tests-01}" ${RC_LIB:---lib} -- "$@" --nocapture --test-threads=1
