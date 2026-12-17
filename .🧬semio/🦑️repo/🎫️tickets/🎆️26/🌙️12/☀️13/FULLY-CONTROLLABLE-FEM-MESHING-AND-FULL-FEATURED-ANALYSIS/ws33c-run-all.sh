#!/bin/sh
# ws33c: reach/growth settings: runs every affected suite, logs under 🗑️generated/ws33c-logs
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws33c-logs"; mkdir -p "$L"
W2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
sh "$D/ws19-run.sh" "$W2" "$L/c1.txt" test -p semio-s-artifact-fem-2d-model -p semio-s-artifact-fem-2d-io -p semio-s-artifact-fem-2d-editor-commands -p semio-s-artifact-fem-2d-editor-panels -p semio-s-artifact-fem-2d-editor --release --no-fail-fast --message-format short -- --test-threads 2
sh "$D/ws19-run.sh" "$W2" "$L/s1.txt" test -p semio-s-artifact-fem-2d-editor-session --release --no-fail-fast --message-format short -- --skip scales_linearly --test-threads 2
sh "$D/ws19-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem" "$L/a1.txt" test -p semio-s-fem-app-surface --release --no-fail-fast --message-format short -- --test-threads 2
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33c-logs/t1 semio-s-artifact-fem-3d-model --release --no-fail-fast -p semio-s-artifact-fem-3d-io -p semio-s-artifact-fem-3d-editor-commands -p semio-s-artifact-fem-3d-editor-panels -p semio-s-artifact-fem-3d-engine -- --test-threads 2
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33c-logs/t2 semio-s-artifact-fem-3d-editor-visual-job --release --lib --no-fail-fast -- adaptive --test-threads 2
echo done > "$L/done"
