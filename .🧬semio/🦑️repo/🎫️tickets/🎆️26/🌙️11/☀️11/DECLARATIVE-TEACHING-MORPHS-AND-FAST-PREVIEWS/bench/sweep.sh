#!/usr/bin/env bash
# Usage: sweep.sh <reps> <items...>: the synthetic morph scene (before = snapshot toolkit, after = declarative stage under preview and final), 854x480@15, one process at a time; every result JSON is kept as keep/syn-<items>-<rep>-<variant>.json.
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
A="$T/bench"
reps=$1; shift
mkdir -p "$T/🗑️generated/keep"
for items in "$@"; do
  for rep in $(seq 1 "$reps"); do
    SYN_ITEMS=$items SCRIPT_BASE="$A/fixture_synthetic.py" SCRIPT_LIVE="$A/synthetic-stage/🐍️.py" bash "$A/chain.sh" x MorphBench 0 base-ql15 live-preview live-final
    for v in base-ql15 live-preview live-final; do cp "$T/🗑️generated/bench-$v/bench-$v.json" "$T/🗑️generated/keep/syn-$items-$rep-$v.json"; done
  done
done
echo sweep-done
