#!/usr/bin/env bash
# 🗂️ Runs the fem2d one-shot removeSelection law natively in private lane C:\t\cm. Usage: cm-remove-selection-test.sh [filter]
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" || exit 2
mkdir -p /c/t/cmtmp "$T/🗑️generated/cm"
export TMP='C:\t\cmtmp' TEMP='C:\t\cmtmp' TMPDIR='C:\t\cmtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\cm' CARGO_BUILD_BUILD_DIR='C:\t\cm' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
cargo test -j 3 --config 'unstable.build-dir-new-layout=false' --config profile.dev.debug=0 --config profile.test.debug=0 -p semio-s-artifact-fem-2d-editor --test editor_app "${1:-one_shot_remove_selection}" > "$T/🗑️generated/cm/remove-selection-test.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/cm/remove-selection-test.log"
