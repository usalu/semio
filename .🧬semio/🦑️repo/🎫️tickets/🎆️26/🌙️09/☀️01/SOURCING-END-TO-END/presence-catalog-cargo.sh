#!/bin/sh
# 🧪️ Runs the sourcing presence and catalog:out Rust tests natively (curation workspace). Usage: sh presence-catalog-cargo.sh [suffix]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
R=/Users/ueli/Documents/semio
PATH="$(ls -d $R/.cache/b/t/m/bun/*/ | head -1):$PATH"; export PATH
export CARGO_TARGET_DIR=/Users/ueli/t/src-curation CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-curation-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "$R/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation" || exit 1
mkdir -p "$OUT"; while [ "$(pgrep -f 'cargo (build|test|check)' | wc -l)" -ge 3 ]; do sleep 30; done
cargo test -j 2 -p semio-s-artifact-sourcing-curation-editor-tests --test editor_app -- --test-threads=1 presence_tests > "$OUT/presence-catalog-test$1.txt" 2>&1
echo "exit $?" > "$OUT/presence-catalog-driver$1.log"
