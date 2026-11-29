#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
name="$1"; shift
packages=(semio-s-artifact-puzzle-2d-v1 semio-s-artifact-puzzle-2d-history-edit-runtime-tests semio-s-artifact-puzzle-2d-text-inverse semio-s-artifact-puzzle-2d-pdf-export semio-s-artifact-puzzle-2d)
serial=(-Z profile-rustflags); for p in "${packages[@]}"; do serial+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]"); done
unset SEMIO_NATIVE_LANE
SEMIO_NATIVE_CARGO_JOBS=1 repo capacity run --memory=4800 -- timeout 14400 bash "$T/current-native-tests.sh" ◻️2d "${serial[@]}" "$@" > "$G/l2d6-$name.log" 2>&1
rc=$?
echo "RC:$rc" >> "$G/l2d6-$name.log"
