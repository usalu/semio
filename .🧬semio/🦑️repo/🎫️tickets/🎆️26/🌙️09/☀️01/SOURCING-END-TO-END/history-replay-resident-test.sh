#!/bin/zsh
# Plain-cargo run of the replay-resident law of the history revert fix (shared wave env, -j 2). Usage: history-replay-resident-test.sh <test-filter> <log-name>
cd /Users/ueli/Documents/semio
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-e2e/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_MIN_STACK=134217728
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
cargo test -j 2 --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/📦️packages/🦀️rust/Cargo.toml" --lib -- "$1" --test-threads=1 > "$T/🗑️generated/history-$2.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/history-$2.log"
