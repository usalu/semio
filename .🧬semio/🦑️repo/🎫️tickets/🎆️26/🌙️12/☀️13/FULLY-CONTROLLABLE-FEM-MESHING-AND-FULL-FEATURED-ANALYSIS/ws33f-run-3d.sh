#!/bin/sh
D="$(cd "$(dirname "$0")" && pwd)"; mkdir -p "$D/🗑️generated/ws33f"
for p in semio-s-artifact-fem-3d-model semio-s-artifact-fem-3d-io semio-s-artifact-fem-3d-editor-commands semio-s-artifact-fem-3d-editor-panels semio-s-artifact-fem-3d-engine; do
  CARGO_CMD=test sh "$D/ws31-ct.sh" ws33f/3d-$p $p --release --no-fail-fast -- --test-threads 2
done
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33f/3d-job semio-s-artifact-fem-3d-editor-visual-job --release --lib --no-fail-fast -- adaptive --test-threads 2
echo done > "$D/🗑️generated/ws33f/done3d"
