#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"
export RUST_TEST_THREADS=2
for t in editor_app editor_app_2 editor_live_cleanup editor_boot; do
  bash "$D/ws40-ct.sh" 2d "s2d-$t" semio-s-artifact-fem-2d-editor --test "$t" --no-fail-fast
done
echo done > "$D/🗑️generated/ws40/s2d-done.txt"
