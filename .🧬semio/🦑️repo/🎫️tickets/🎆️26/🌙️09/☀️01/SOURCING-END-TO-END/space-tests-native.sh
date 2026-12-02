#!/bin/sh
cd /Users/ueli/Documents/semio/🌎️hub || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
repo capacity run --memory=2048 --cpu=2 -- cargo test -j 2 --manifest-path Cargo.toml -p semio-hub-space-app > "$G/space-tests-4.log" 2>&1
repo capacity run --memory=2048 --cpu=2 -- cargo test -j 2 --manifest-path Cargo.toml -p semio-hub-space-laws > "$G/space-tests-5.log" 2>&1
echo done > "$G/space-tests-native-done"
