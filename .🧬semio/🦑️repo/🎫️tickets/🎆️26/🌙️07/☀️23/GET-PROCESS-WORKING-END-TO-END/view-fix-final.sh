#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
: > $G/final.txt
run() { name=$1; dir=$2; shift 2; cd "$dir" || return; for try in 1 2 3 4; do RUST_BACKTRACE=1 "$@" > $G/final-$name.txt 2>&1; rc=$?; grep -q "SIGTERM\|could not compile" $G/final-$name.txt || break; sleep 120; done; echo "$name exit $rc" >> $G/final.txt; }
P="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"; F="/Users/ueli/Documents/semio/🧰️framework"
run laws "$P" cargo test -j 2 -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior armed_generic -- --test-threads=1
run view "$F" cargo test -j 2 -p semio-framework-manifest-view-model
run refresh "$F" cargo test -j 2 -p semio-plugin-tests-12-2 surface_context_refresh_projects
run surface "$F" cargo check -j 2 -p semio-plugin-runtime-ops-surface
echo done >> $G/final.txt
