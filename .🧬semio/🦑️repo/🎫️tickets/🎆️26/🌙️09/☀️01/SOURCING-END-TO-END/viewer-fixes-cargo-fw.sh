#!/bin/sh
# 🧪️ Native cargo of the viewer-fixes ticket for the framework workspace (the plugin-tests-14 companion), on its own target dir.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; R=/Users/ueli/Documents/semio
label=$1; shift
PATH="$(ls -d $R/.cache/b/t/m/bun/*/ | head -1):$PATH"; export PATH
export CARGO_TARGET_DIR=/Users/ueli/t/src-vf-fw CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-vf-fw-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_MIN_STACK=134217728
cd "$R" || exit 1
cargo "$@" > "$T/🗑️generated/vf-$label.txt" 2>&1
echo "exit $?" >> "$T/🗑️generated/vf-$label.txt"
