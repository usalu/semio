#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
: > $G/view-fix2.txt
run() { name=$1; dir=$2; shift 2; cd "$dir" || return; for try in 1 2 3 4; do RUST_BACKTRACE=1 "$@" > $G/view-fix2-$name.txt 2>&1; rc=$?; grep -q SIGTERM $G/view-fix2-$name.txt || break; done; echo "$name exit $rc" >> $G/view-fix2.txt; }
P="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"
run laws "$P" cargo test -j 2 -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior
run view "/Users/ueli/Documents/semio/🧰️framework" cargo test -j 2 -p semio-framework-manifest-view-model
echo done >> $G/view-fix2.txt
