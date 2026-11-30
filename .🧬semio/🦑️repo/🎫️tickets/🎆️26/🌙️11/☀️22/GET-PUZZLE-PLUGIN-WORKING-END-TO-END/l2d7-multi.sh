#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
name=$1
unset SEMIO_NATIVE_LANE
export SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=1
run(){ bash "$T/current-native-tests.sh" ◻️2d -Z profile-rustflags "$@"; echo "STEP-RC:$?"; }
repo capacity run --memory=${MEM:-3000} -- timeout 14400 bash -c "
$(declare -f run); T='$T'
run -p semio-s-artifact-puzzle-2d-mut-any-5 --lib --no-fail-fast -- canonical --nocapture
run -p semio-s-artifact-puzzle-2d-text-inverse --test owned-text --no-fail-fast -- --nocapture
" > "$G/l2d7-$name.log" 2>&1
echo "RC:$?" >> "$G/l2d7-$name.log"
