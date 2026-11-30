#!/usr/bin/env bash
set -u
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
cd /home/deck/semio
tag=$1; pkg=$2; shift 2
export SEMIO_NATIVE_LANE=${LANE:-5d} SEMIO_NATIVE_CARGO_JOBS=${JOBS:-2} SEMIO_NATIVE_REFRESH_LOCK=${REFRESH:-0}
mem=${MEM:-4000}
repo capacity run --memory=$mem -- timeout 14400 bash "$T/current-native-tests.sh" ${TREE:-🖐️5d} -Z profile-rustflags --config "profile.test.package.\"$pkg\".rustflags=[\"-Zno-parallel-backend\"]" -p "$pkg" "$@" > "$G/l5d7-$tag.log" 2>&1
rc=$?; echo "RC:$rc $(date +%H:%M:%S)" >> "$G/l5d7-$tag.log"
