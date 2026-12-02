#!/usr/bin/env bash
set -u

ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
export SEMIO_NATIVE_CARGO_JOBS=1

bash "$ticket/current-native-tests.sh" ◻️2d -Z profile-rustflags \
  --config 'profile.test.package."semio-s-artifact-stdio-dwg-snapshot-objects-tables".rustflags=["-Zno-parallel-backend"]' \
  --config 'profile.test.package."semio-s-artifact-puzzle-2d-text-inverse".rustflags=["-Zno-parallel-backend"]' \
  -p semio-s-artifact-puzzle-2d-text-inverse --test owned-text -- --nocapture --test-threads=1 \
  > "$output/codex-2d-owned-scalar-current.log" 2>&1
owned=$?
printf '%s\n' "2D owned text exited $owned"

bash "$ticket/codex-3d-parent-witness.sh"
witness=$?
printf '%s\n' "3D cancellation and gestures exited $witness"

if ((owned != 0)); then exit "$owned"; fi
exit "$witness"
