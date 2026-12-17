#!/bin/sh
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws33e"
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33e/t1c semio-s-artifact-fem-3d-engine --release --lib --no-fail-fast -- --test-threads 2
sh "$D/ws19-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" "$L/e1.txt" test -p semio-s-artifact-fem-2d-engine --release --no-fail-fast --message-format short -- --test-threads 2
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33e/t2b semio-s-artifact-fem-3d-editor-visual-job --release --lib --no-fail-fast -- adaptive --test-threads 2
echo done > "$L/done2"
