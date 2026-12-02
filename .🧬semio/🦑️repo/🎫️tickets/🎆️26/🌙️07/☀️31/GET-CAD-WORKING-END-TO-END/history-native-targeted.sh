#!/bin/sh
# 🧪️ Target the prior conflict-history refusal in the ticket's existing native Cargo store.
set -eu
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END'
E='/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust'
unset RUSTC_WRAPPER CARGO_HOME
export CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR=/Users/ueli/t/cad-test CARGO_BUILD_RUSTC=/Users/ueli/t/cad-bin/rustc-bound CARGO_BUILD_BUILD_DIR=/Users/ueli/t/cad-test-b
export CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 RUST_MIN_STACK=67108864
cd "$E"
cargo +nightly-2026-07-20 test -p semio-s-artifact-cad-cad-editor --test cad_editor_history_convergence context::quick::conflict_history_edits_end_to_end -- --exact --test-threads=1 > "$T/🗑️generated/history-native-targeted.log" 2>&1
