#!/usr/bin/env bash
# Runs store bin-01 or bin-05 natively in the private vt dirs. Usage: vcs-law-store-run.sh <log tag> <01|05> [test filter...]
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/vt"; mkdir -p "$G" /c/t/vttmp
export TMP='C:\t\vttmp' TEMP='C:\t\vttmp' TMPDIR='C:\t\vttmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
export CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false CARGO_TARGET_DIR='C:\t\vt' CARGO_BUILD_BUILD_DIR='C:\t\vt'
TAG="$1"; BIN="$2"; shift 2
S="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests"
case "$BIN" in 01) D="$S/🏙️bin-01/📦️packages/🦀️rust"; P=semio-os-store-tests-01;; 05) D="$S/🌅️bin-05/📦️packages/🦀️rust"; P=semio-os-store-tests-05;; esac
cd "$D" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$P" --no-fail-fast -- "$@" > "$G/$TAG.log" 2>&1
echo "rc=$?" >> "$G/$TAG.log"
