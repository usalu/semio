#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
name=$1; shift
unset SEMIO_NATIVE_LANE
SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=1 repo capacity run --memory=${MEM:-2800} -- timeout 14400 bash "$T/current-native-tests.sh" ◻️2d -Z profile-rustflags "$@" > "$G/l2d7-$name.log" 2>&1
echo "RC:$?" >> "$G/l2d7-$name.log"
