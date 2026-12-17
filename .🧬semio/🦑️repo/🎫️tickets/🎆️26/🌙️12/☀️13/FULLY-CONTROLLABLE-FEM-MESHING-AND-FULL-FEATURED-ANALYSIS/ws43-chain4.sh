#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws43"
W2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
export RUST_TEST_THREADS=2
rm -f "$L/done"
bash "$D/ws43-run.sh" "$W2" "$L/engine2.txt" test -p semio-s-artifact-fem-2d-engine --no-fail-fast -- --test-threads 2
bash "$D/ws43-run.sh" "$W2" "$L/session2.txt" test -p semio-s-artifact-fem-2d-editor-session --no-fail-fast -- --test-threads 2
bash "$D/ws43-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem" "$L/app-surface2.txt" test -p semio-s-fem-app-surface --no-fail-fast -- --test-threads 2
echo done > "$L/done"
