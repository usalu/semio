#!/usr/bin/env bash
set -u

ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
export SEMIO_NATIVE_CARGO_JOBS=1
status=0

run_stage() {
  local log=$1
  shift
  "$@" > "$output/$log" 2>&1
  local result=$?
  if ((result != 0)); then status=$result; fi
  printf '%s exited %s\n' "$log" "$result"
}

run_stage codex-3d-publication-custody-serial.log \
  bash "$ticket/current-native-tests.sh" 🧊️3d -Z profile-rustflags \
  --config 'profile.test.package."semio-plugin-actor-input-decoder".rustflags=["-Zno-parallel-backend"]' \
  --config 'profile.test.package."semio-s-artifact-puzzle-3d-editor".rustflags=["-Zno-parallel-backend"]' \
  -p semio-s-artifact-puzzle-3d-editor --test editor-gestures \
  mutation_latency::one_mutation_publishes_in_a_bounded_size_independent_number_of_host_turns -- --exact --nocapture

run_stage codex-5d-fill-replay-native.log \
  env SEMIO_NATIVE_LANE=5d bash "$ticket/current-native-tests.sh" 🖐️5d -Z profile-rustflags \
  --config 'profile.test.package."semio-s-artifact-puzzle-5d-host-admission-tests".rustflags=["-Zno-parallel-backend"]' \
  -p semio-s-artifact-puzzle-5d-host-admission-tests --lib -- --test-threads=1

run_stage codex-browser-wasm-final.log \
  env PUZZLE_BROWSER_OUTPUT="$output/codex-browser-pkg" bash "$ticket/lweb-browser-build-noinc.sh"

exit "$status"
