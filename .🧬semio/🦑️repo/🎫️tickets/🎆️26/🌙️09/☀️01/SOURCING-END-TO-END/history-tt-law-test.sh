#!/bin/zsh
# Plain-cargo run of the language-agnostic time-travel lifecycle laws that pin the rerun rule (shared wave env, -j 2).
cd /Users/ueli/Documents/semio
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-e2e/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
cargo test -j 2 --manifest-path "🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🦀️rust/Cargo.toml" --lib -- every_scenario_replays every_context_reviews_as_the_fixture_says > "$T/🗑️generated/history-ttlaw.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/history-ttlaw.log"
