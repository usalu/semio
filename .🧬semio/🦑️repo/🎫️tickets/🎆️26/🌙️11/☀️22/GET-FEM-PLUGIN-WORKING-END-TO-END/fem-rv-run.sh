#!/usr/bin/env bash
# 🧠️ rv agent cargo runner. Usage: fem-rv-run.sh <check|test> <3d|2d> [test target] [filter]
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/rv" /c/t/rvtmp
export CARGO_BUILD_BUILD_DIR='C:\t\rv' CARGO_TARGET_DIR='C:\t\rv' TMP='C:\t\rvtmp' TEMP='C:\t\rvtmp' TMPDIR='C:\t\rvtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
if [ "$2" = 2d ]; then DIR="$A/◻️2d"; PKG=semio-s-artifact-fem-2d-editor; else DIR="$A/🧊️3d"; PKG=semio-s-artifact-fem-3d-editor; fi
LOG="${RV_LOG:-$T/🗑️generated/rv/$1-$2-${3//[^A-Za-z0-9_]/_}.log}"
C=(--config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""')
cd "$DIR"
if [ "$1" = check ]; then cargo check -j 3 "${C[@]}" -p "$PKG" --lib > "$LOG" 2>&1
else cargo test -j 3 "${C[@]}" -p "${PKG_OVERRIDE:-$PKG}" $3 -- ${RV_NOCAP---nocapture} $4 > "$LOG" 2>&1; fi
echo "rc=$?" >> "$LOG"
