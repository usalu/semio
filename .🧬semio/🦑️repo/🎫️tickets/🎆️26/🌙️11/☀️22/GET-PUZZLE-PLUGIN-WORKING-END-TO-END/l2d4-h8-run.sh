#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"
run() { echo "=== STEP $*"; bash "$T/current-native-tests.sh" "◻️2d" "$@"; echo "=== EXIT $?"; }
run -p semio-s-artifact-puzzle-2d-history-edit-runtime-tests -- replay_progress a_long_remote
run -p semio-s-artifact-puzzle-2d-mutations --lib -- retained_clone canonical_native
run -p semio-s-artifact-puzzle-2d-history-edit-runtime-tests -- a_hundred_placement --nocapture
