#!/bin/sh
T="$(cd "$(dirname "$0")" && pwd)"
BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd "$T"
for r in "$@"; do printf "rows %s: " "$r"; PROBE_ABS="$T/🗑️generated/e2e/bisect/r${r}c3-inline.xlsx" timeout 100 "$BUN" e2e-probe-flicker.ts 2>&1 | grep -E "^LINES"; done
