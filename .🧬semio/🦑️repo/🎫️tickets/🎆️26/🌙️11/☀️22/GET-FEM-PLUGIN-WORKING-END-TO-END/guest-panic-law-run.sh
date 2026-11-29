#!/usr/bin/env bash
# 🧠️ Runs the guest-panic laws natively in private gp dirs. Usage: guest-panic-law-run.sh <3d|2d> <test filter> <tag>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/gp" /c/t/gptmp
export CARGO_BUILD_BUILD_DIR='C:\t\gp' CARGO_TARGET_DIR='C:\t\gp' TMP='C:\t\gptmp' TEMP='C:\t\gptmp' TMPDIR='C:\t\gptmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
LOG="$T/🗑️generated/gp/law-$1-${3:-run}.log"
if [ "$1" = 2d ]; then DIR="$A/◻️2d"; PKG=semio-s-artifact-fem-2d-editor; else DIR="$A/🧊️3d"; PKG=semio-s-artifact-fem-3d-editor; fi
(cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$PKG" --test editor_app_2 -- --nocapture "${2}") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
