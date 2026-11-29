#!/bin/sh
# 🧪 Native cargo run of the Restock progress and cancellation laws (own target dir, -j 2, waits for any wasm32 build and for memory).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
R=/Users/ueli/Documents/semio
while pgrep -f "bin/cargo build.*wasm32" >/dev/null; do sleep 20; done
while [ "$(memory_pressure | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p')" -lt 30 ]; do sleep 20; done
export CARGO_TARGET_DIR=/Users/ueli/t/src-restock CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-restock-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "$R/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
cargo test -p semio-s-artifact-sourcing-curation-editor-tests --test editor_commands --test editor_actions -j 2 -- --test-threads=1 stock restock retained > "$OUT/restock-progress-cargo.txt" 2>&1
echo "exit $?" >> "$OUT/restock-progress-cargo.txt"
