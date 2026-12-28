#!/bin/zsh
# usage: ORIGIN=… probes/resize-runs.sh <out-folder> [runs] — every way of resize-handle.mjs, fresh page each time; DIAG=1 repeats one with diagnostics.
kit="${0:A:h:h}"
for way in drag fill-press both sideways; do
  for run in {1..${2:-5}}; do
    echo "== $way $run"
    WAY=$way DEADLINE=300 $kit/run-direct.sh rh-$way-$run probe --probe $kit/probes/resize-handle.mjs --locale en --out $1/$way-$run 2>&1 | grep -E "^\[resize\]|^\[accept\]"
  done
done
