#!/bin/sh
# 🧪️ Native cargo of the viewer-fixes ticket on the warm curation target dirs (the repo gate cannot carry a cold check on this host).
# Usage: sh viewer-fixes-cargo.sh <label> <cargo args...>   (from anywhere; log in 🗑️generated/vf-<label>.txt)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; R=/Users/ueli/Documents/semio
label=$1; shift
PATH="$(ls -d $R/.cache/b/t/m/bun/*/ | head -1):$PATH"; export PATH
export CARGO_TARGET_DIR=/Users/ueli/t/src-curation CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-curation-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "$R/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
cargo "$@" > "$T/🗑️generated/vf-$label.txt" 2>&1
echo "exit $?" >> "$T/🗑️generated/vf-$label.txt"
