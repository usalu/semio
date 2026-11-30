#!/bin/zsh
# Plain-cargo run of one sourcing curation editor-tests target (shared wave env, -j 1). Usage: editor-app-run.sh <target> <log-name>
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation"
export CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-e2e/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
cargo test -j 1 -p semio-s-artifact-sourcing-curation-editor-tests --test "$1" > "$T/🗑️generated/$2.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/$2.log"
