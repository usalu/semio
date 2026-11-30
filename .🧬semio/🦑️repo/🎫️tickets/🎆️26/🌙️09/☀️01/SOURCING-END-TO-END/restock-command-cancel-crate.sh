#!/bin/sh
# 🧪 Native cargo run of the editor-tests crate targets, one target per cargo run (-j 1, retried when the warden SIGTERMs rustc).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
for target in ${TARGETS:-editor_commands editor_actions}; do
  for try in 1 2 3 4; do
    cargo test -p semio-s-artifact-sourcing-curation-editor-tests -j 1 --test "$target" -- --test-threads=1 > "$OUT/restock-command-cancel-crate-$target.log" 2>&1
    grep -q "SIGTERM" "$OUT/restock-command-cancel-crate-$target.log" || break
    sleep 20
  done
done
echo done > "$OUT/restock-command-cancel-crate.done"
