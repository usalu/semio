#!/bin/sh
# 🧪 Native cargo run of the Restock command and cancel laws (shared wave target dir, -j 2).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
cargo test -p semio-s-artifact-sourcing-curation-editor-tests -j 2 --test editor_commands -- --test-threads=1 "$@" > "$OUT/restock-command-cancel-$1.log" 2>&1
echo "exit $?" >> "$OUT/restock-command-cancel-$1.log"
