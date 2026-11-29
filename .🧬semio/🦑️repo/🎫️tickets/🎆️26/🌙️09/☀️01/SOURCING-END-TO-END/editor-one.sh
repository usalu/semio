#!/bin/sh
# 🧪 One editor-tests test per process (own target dir, -j 2, from the plugin workspace dir). Usage: editor-one.sh <log-name> <cargo test args...>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-2PiOKb/226a7866-b248-4914-ac53-fb7ecfa60ad0/scratchpad"
NAME="$1"; shift
while pgrep -f "bin/cargo build.*wasm32-wasip2" >/dev/null; do sleep 20; done
while [ "$(memory_pressure | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p')" -lt 30 ]; do sleep 20; done
export CARGO_TARGET_DIR=/Users/ueli/t/src-editor CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-editor-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
cargo test -p semio-s-artifact-sourcing-curation-editor-tests -j 2 "$@" > "$OUT/editor-$NAME.log" 2>&1
echo "exit $?" >> "$OUT/editor-$NAME.log"
