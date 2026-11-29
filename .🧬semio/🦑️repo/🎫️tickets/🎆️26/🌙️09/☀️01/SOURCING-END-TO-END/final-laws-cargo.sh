#!/bin/sh
# 🧪️ Native cargo run of the two laws added for the sourcing end-to-end ticket: the History panel Checkout Checkpoint row and the sourcing transfer commands (own target dir, -j 2, one test process per filter).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"; R=/Users/ueli/Documents/semio
export CARGO_TARGET_DIR=/Users/ueli/t/src-final-laws CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-final-laws-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "$R/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
cargo test -p semio-s-artifact-sourcing-curation-editor-tests --test editor_actions -j 2 -- --test-threads=1 the_document_and_file_transfers > "$OUT/final-laws-sourcing.txt" 2>&1
echo "exit $?" >> "$OUT/final-laws-sourcing.txt"
cd "$R" || exit 1
cargo test -p semio-plugin-time-travel-panel --lib -j 2 -- --test-threads=1 the_history_panel_offers_checkout > "$OUT/final-laws-history.txt" 2>&1
echo "exit $?" >> "$OUT/final-laws-history.txt"
