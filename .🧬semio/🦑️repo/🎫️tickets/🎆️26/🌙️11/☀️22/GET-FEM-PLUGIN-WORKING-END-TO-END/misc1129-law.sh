#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/misc1129"; mkdir -p "$G" /c/t/m9tmp
export CARGO_TARGET_DIR='C:\t\m9' TMP='C:\t\m9tmp' TEMP='C:\t\m9tmp' TMPDIR='C:\t\m9tmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
(cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-3d-editor --test editor_app_2 --message-format short "$@") > "$G/law.log" 2>&1
echo "rc=$?" >> "$G/law.log"
