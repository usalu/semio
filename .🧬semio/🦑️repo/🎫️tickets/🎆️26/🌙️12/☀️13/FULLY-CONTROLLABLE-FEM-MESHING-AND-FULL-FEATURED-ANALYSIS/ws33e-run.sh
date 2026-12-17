#!/bin/sh
# ws33e: 3D budget, error rise and per-pass history; logs under 🗑️generated/ws33e
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws33e"; mkdir -p "$L"
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33e/t1 semio-s-artifact-fem-3d-engine --release --lib --no-fail-fast -- --test-threads 2
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33e/t2 semio-s-artifact-fem-3d-editor-visual-job --release --lib --no-fail-fast -- adaptive --test-threads 2
sh "$D/ws19-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" "$L/s1.txt" test -p semio-s-artifact-fem-2d-editor-session --release --no-fail-fast --message-format short -- --skip scales_linearly --test-threads 2
echo done > "$L/done"
