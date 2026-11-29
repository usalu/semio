#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; S="$G/coord-heavy-summary.txt"
packages=(semio-s-artifact-puzzle-2d-history-edit-runtime-tests semio-s-artifact-puzzle-2d-text-inverse semio-s-artifact-puzzle-2d-pdf-export semio-s-artifact-puzzle-2d semio-s-artifact-puzzle-5d-tests semio-s-artifact-puzzle-5d-mut-any-5 semio-s-artifact-puzzle-5d-host-admission-tests)
flags(){ local prefix="$1"; serial=(-Z profile-rustflags); for p in "${packages[@]}"; do case "$p" in "$prefix"*) serial+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]");; esac; done; }
idle(){ until ! pgrep -f 'lguest-deps[.]sh' >/dev/null; do sleep 20; done; sleep 60; until ! pgrep -f 'memory=6500[ ]' >/dev/null; do sleep 20; done; }
run(){ repo capacity run --memory="$2" -- timeout 14400 bash "$T/current-native-tests.sh" "${@:3}" > "$G/coord-heavy-$1.log" 2>&1; local rc=$?; echo "RC:$rc" >> "$G/coord-heavy-$1.log"; echo "$(date +%H:%M) $1 rc=$rc $(grep -aE '^test result|could not compile|SIGTERM' "$G/coord-heavy-$1.log" | tail -3 | tr '\n' ' ' | cut -c1-400)" >> "$S"; }
idle
flags semio-s-artifact-puzzle-5d; export SEMIO_NATIVE_LANE=5d; run 5d-host-admission 5500 🖐️5d "${serial[@]}" -p semio-s-artifact-puzzle-5d-host-admission-tests --lib
unset SEMIO_NATIVE_LANE; flags semio-s-artifact-puzzle-2d; run 2d-workspace 5500 ◻️2d "${serial[@]}" --workspace --no-fail-fast
