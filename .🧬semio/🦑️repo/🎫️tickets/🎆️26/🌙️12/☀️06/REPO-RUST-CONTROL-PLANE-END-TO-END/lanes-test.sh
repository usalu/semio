#!/bin/sh
# Runs the native crate tests matching $1 (default all) with the shared recipe; the log lands in the ticket generated folder and a filtered summary is printed.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END"
cd /Users/ueli/Documents/semio || exit 1
env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/488466868768/scratchpad/t nice -n 10 cargo test -j2 -p semio-framework-repo-cargo-native "$@" > "$T/🗑️generated/lanes-test.log" 2>&1
grep -E "^test |^test result|^error(\[|:)|panicked at|^  left|^ right|^\s+--> .*(🛤️native)" "$T/🗑️generated/lanes-test.log" | cut -c1-400 | head -60
