#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
D="$1"; shift
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$D" || exit 2
P=semio-s-artifact-fem-3d-editor; [ "$D" != "🧊️3d" ] && P=semio-s-artifact-fem-2d-editor
export TMP='C:\t\mqtmp' TEMP='C:\t\mqtmp' TMPDIR='C:\t\mqtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\mq' CARGO_BUILD_BUILD_DIR='C:\t\mq' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
G="$T/🗑️generated/mq"
[ -n "$TRACE" ] && export SEMIO_COMMAND_COST_TRACE=1
cargo test -j 3 --config unstable.build-dir-new-layout=false -p $P --test editor_app "$@" -- --nocapture --test-threads=1 > "$G/mq-$LABEL.log" 2>&1
echo "rc=$?" >> "$G/mq-$LABEL.log"
