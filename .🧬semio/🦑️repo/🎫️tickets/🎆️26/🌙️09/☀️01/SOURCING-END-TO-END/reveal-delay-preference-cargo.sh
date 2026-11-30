#!/bin/sh
# 🧪 Native cargo run of the os-config companion laws incl. the operation reveal delay leaf (shared wave target dir, -j 2).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🎚️config/🧪️tests/🌌️companion-2/📦️packages/🦀️rust" || exit 1
cargo test -p semio-os-config-tests-2 -j 2 -- --test-threads=2 "$@" > "$OUT/reveal-delay-preference-cargo.log" 2>&1
echo "exit $?" >> "$OUT/reveal-delay-preference-cargo.log"
