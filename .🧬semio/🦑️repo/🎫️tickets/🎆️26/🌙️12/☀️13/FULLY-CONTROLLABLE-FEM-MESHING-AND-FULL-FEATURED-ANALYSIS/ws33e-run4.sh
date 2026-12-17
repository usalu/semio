#!/bin/sh
D="$(cd "$(dirname "$0")" && pwd)"; L="$D/🗑️generated/ws33e"
CARGO_CMD=test sh "$D/ws31-ct.sh" ws33e/t3 semio-s-artifact-fem-3d-engine --release --lib --no-fail-fast -- default_budget --test-threads 1
echo done > "$L/done4"
