#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d" || exit 1
: > $G/view-fix.txt
run() { name=$1; shift; for try in 1 2 3 4; do RUST_BACKTRACE=1 "$@" > $G/view-fix-$name.txt 2>&1; rc=$?; grep -q SIGTERM $G/view-fix-$name.txt || break; done; echo "$name exit $rc" >> $G/view-fix.txt; }
run laws cargo test -j 2 -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior
run unit cargo test -j 2 -p semio-s-artifact-process-process3d-editor --lib
run view cargo test -j 2 -p semio-framework-manifest-view-model
run surface cargo check -j 2 -p semio-plugin-runtime-ops-surface
echo done >> $G/view-fix.txt
