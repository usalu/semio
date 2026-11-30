#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
name=$1
unset SEMIO_NATIVE_LANE
export SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=1
run(){ timeout "$1" bash "$T/current-native-tests.sh" ◻️2d -Z profile-rustflags "${@:2}"; echo "STEP-RC:$?"; }
repo capacity run --memory=${MEM:-3000} -- bash -c "
$(declare -f run); T='$T'
echo START \$(date +%T)
run 3000 -p semio-s-artifact-puzzle-2d-text-inverse --test owned-text --no-fail-fast -- --nocapture
echo MID \$(date +%T)
run 900 -p semio-s-artifact-puzzle-2d-history-edit-runtime-tests --no-fail-fast -- a_hundred_placement --test-threads=1 --nocapture
echo END \$(date +%T)
" > "$G/l2d8-$name.log" 2>&1
echo "RC:$?" >> "$G/l2d8-$name.log"
