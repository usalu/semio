#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
packages=(semio-s-artifact-puzzle-2d-v1 semio-s-artifact-puzzle-2d-history-edit-runtime-tests semio-s-artifact-puzzle-2d-text-inverse semio-s-artifact-puzzle-2d-pdf-export semio-s-artifact-puzzle-2d)
serial=(-Z profile-rustflags); for p in "${packages[@]}"; do serial+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]"); done
unset SEMIO_NATIVE_LANE
SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=2 repo capacity run --memory=4000 -- timeout 14400 bash "$T/current-native-tests.sh" ◻️2d "${serial[@]}" --workspace --no-fail-fast > "$G/l2d6-ws.log" 2>&1
echo "RC:$?" >> "$G/l2d6-ws.log"
