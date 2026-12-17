#!/bin/sh
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws33f"; mkdir -p "$L"
W2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
for p in semio-s-artifact-fem-2d-model semio-s-artifact-fem-2d-io semio-s-artifact-fem-2d-editor-commands semio-s-artifact-fem-2d-editor-panels semio-s-artifact-fem-2d-editor-results-window semio-s-artifact-fem-2d-engine; do
  sh "$D/ws19-run.sh" "$W2" "$L/$p.txt" test -p "$p" --release --no-fail-fast --message-format short -- --test-threads 2
done
sh "$D/ws19-run.sh" "$W2" "$L/session.txt" test -p semio-s-artifact-fem-2d-editor-session --release --no-fail-fast --message-format short -- --skip scales_linearly --test-threads 2
sh "$D/ws19-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem" "$L/app-surface.txt" test -p semio-s-fem-app-surface --release --no-fail-fast --message-format short -- --test-threads 2
echo done > "$L/done2d"
