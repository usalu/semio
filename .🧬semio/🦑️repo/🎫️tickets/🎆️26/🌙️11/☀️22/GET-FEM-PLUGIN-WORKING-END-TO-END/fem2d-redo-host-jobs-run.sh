#!/usr/bin/env bash
# 📮️ Private native run of one law group. Usage: fem2d-redo-host-jobs-run.sh <tag> <cwd> <cargo test args...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/rh" /c/t/rhtmp
LANE=${RH_LANE:-rh}; mkdir -p "/c/t/${LANE}tmp"; WT=$(cygpath -w "/c/t/$LANE"); WTMP=$(cygpath -w "/c/t/${LANE}tmp"); export CARGO_BUILD_BUILD_DIR="$WT" CARGO_TARGET_DIR="$WT" TMP="$WTMP" TEMP="$WTMP" TMPDIR="$WTMP" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
TAG="$1"; CWD="$2"; shift 2; LOG="$T/🗑️generated/rh/run-$TAG.log"; : > "$LOG"
cd "$CWD" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' "$@" >> "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
