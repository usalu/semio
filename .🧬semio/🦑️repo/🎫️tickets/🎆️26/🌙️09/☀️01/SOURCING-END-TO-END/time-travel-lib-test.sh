#!/bin/zsh
# 🕰️ Plain-cargo run of the time-travel crate tests (shared wave env, -j 2). Usage: time-travel-lib-test.sh <log-name> [cargo test args after --]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-e2e/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_MIN_STACK=134217728
cd "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🦀️rust" || exit 1
name="$1"; shift
cargo test -p semio-framework-time-travel -j 2 --lib -- "$@" --test-threads=1 > "$T/🗑️generated/time-travel-$name.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/time-travel-$name.log"
