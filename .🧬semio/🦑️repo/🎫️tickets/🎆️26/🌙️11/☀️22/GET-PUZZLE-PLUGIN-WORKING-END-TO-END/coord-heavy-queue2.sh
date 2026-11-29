#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; S="$G/coord-heavy-summary.txt"
packages=(semio-s-artifact-puzzle-2d-v1 semio-s-artifact-puzzle-2d-history-edit-runtime-tests semio-s-artifact-puzzle-2d-text-inverse semio-s-artifact-puzzle-2d-pdf-export semio-s-artifact-puzzle-2d)
serial=(-Z profile-rustflags); for p in "${packages[@]}"; do serial+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]"); done
unset SEMIO_NATIVE_LANE
for i in 1 2 3; do
  SEMIO_NATIVE_CARGO_JOBS=1 repo capacity run --memory=4800 -- timeout 14400 bash "$T/current-native-tests.sh" ◻️2d "${serial[@]}" --workspace --no-fail-fast > "$G/coord-heavy-2d-workspace.log" 2>&1; rc=$?
  echo "RC:$rc" >> "$G/coord-heavy-2d-workspace.log"
  echo "$(date +%H:%M) 2d-workspace try $i rc=$rc $(grep -aE '^error: could not compile' "$G/coord-heavy-2d-workspace.log" | tail -2 | tr '\n' ' ' | cut -c1-240) $(grep -ac '^test result' "$G/coord-heavy-2d-workspace.log") results" >> "$S"
  grep -aq 'SIGTERM' "$G/coord-heavy-2d-workspace.log" || exit 0
done
