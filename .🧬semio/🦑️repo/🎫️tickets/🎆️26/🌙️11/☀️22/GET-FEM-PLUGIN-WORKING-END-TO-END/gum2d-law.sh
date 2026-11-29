#!/usr/bin/env bash
# 🌳️ Runs one FEM 2D editor test binary natively in the private g2 lane. Usage: gum2d-law.sh <tag> <test-binary> <filter...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/gum2d"; mkdir -p "$G" /c/t/g2tmp
export CARGO_TARGET_DIR='C:\t\g2' TMP='C:\t\g2tmp' TEMP='C:\t\g2tmp' TMPDIR='C:\t\g2tmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
unset CARGO_BUILD_BUILD_DIR
TAG="$1"; BIN="$2"; shift 2
DIR="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
LOG="$G/$TAG.log"
(cd "$DIR" && cargo test -j 3 --config "build.build-dir='C:/t/g2'" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-2d-editor --test "$BIN" -- --nocapture "$@") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
