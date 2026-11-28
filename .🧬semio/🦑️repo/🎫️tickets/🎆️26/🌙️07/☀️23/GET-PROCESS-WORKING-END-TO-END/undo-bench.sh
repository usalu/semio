#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d" || exit 1
for a in $(seq 1 60); do repo capacity run --memory=7000 --cpu=2 -- cargo test -j 2 -p semio-s-artifact-process-process3d-editor --test process3d_undo_latency "$@" -- --nocapture > $G/undo-bench-out.txt 2>&1; rc=$?; grep -aq "waiting longer cannot help\|signal: 15, SIGTERM" $G/undo-bench-out.txt && { sleep 60; continue; }; break; done; echo "exit $rc" > $G/undo-bench.done
