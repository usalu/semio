#!/usr/bin/env bash
# 🧠️ Runs the results-remaining laws natively in private rw dirs. Usage: fem3d-results-remaining-run.sh <3d|2d> <test filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/rw" /c/t/rwtmp
export CARGO_BUILD_BUILD_DIR='C:\t\rw' CARGO_TARGET_DIR='C:\t\rw' TMP='C:\t\rwtmp' TEMP='C:\t\rwtmp' TMPDIR='C:\t\rwtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
LOG="$T/🗑️generated/rw/law-$1.log"
if [ "$1" = 2d ]; then DIR="$A/◻️2d"; PKG=semio-s-artifact-fem-2d-editor; else DIR="$A/🧊️3d"; PKG=semio-s-artifact-fem-3d-editor; fi
(cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$PKG" --test editor_app_2 -- --nocapture "${2:-set_result_animation}") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
