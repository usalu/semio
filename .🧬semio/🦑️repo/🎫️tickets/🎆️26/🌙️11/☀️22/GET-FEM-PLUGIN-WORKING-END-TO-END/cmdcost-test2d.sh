#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" || exit 2
export TMP='C:\t\cctmp' TEMP='C:\t\cctmp' TMPDIR='C:\t\cctmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\cc' CARGO_BUILD_BUILD_DIR='C:\t\cc' RUSTC_WRAPPER=
G="$T/🗑️generated"
if [ -n "$TRACE" ]; then export SEMIO_COMMAND_COST_TRACE=1; fi
cargo test -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false -p semio-s-artifact-fem-2d-editor --test editor_app "$@" -- --nocapture --test-threads=1 > "$G/cmdcost2d-$LABEL.log" 2>&1
echo "rc=$?" >> "$G/cmdcost2d-$LABEL.log"
