#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
D="$1"; shift
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$D" || exit 2
P=semio-s-artifact-fem-3d-editor; [ "$D" != "🧊️3d" ] && P=semio-s-artifact-fem-2d-editor
export TMP='C:\t\sctmp' TEMP='C:\t\sctmp' TMPDIR='C:\t\sctmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\sc' CARGO_BUILD_BUILD_DIR='C:\t\sc' RUSTC_WRAPPER=
G="$T/🗑️generated"
[ -n "$TRACE" ] && export SEMIO_COMMAND_COST_TRACE=1
cargo test -j 4 --config profile.dev.debug=0 --config profile.test.debug=0 --config unstable.build-dir-new-layout=false -p $P --test editor_app "$@" -- --nocapture --test-threads=1 > "$G/sc/sc-$LABEL.log" 2>&1
echo "rc=$?" >> "$G/sc/sc-$LABEL.log"
