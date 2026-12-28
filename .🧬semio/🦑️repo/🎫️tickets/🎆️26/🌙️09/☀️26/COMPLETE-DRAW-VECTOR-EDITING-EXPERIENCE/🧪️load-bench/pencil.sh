#!/bin/zsh
# usage: [PRODUCTS=<…/browser/prototype>] pencil.sh [strokes…]  — the first test of a new component: pencil series of 20, 100 and 300 strokes,
# hand-like (80 samples, 20–40 cubics) and wiggly (400 samples, about 141 cubics). Per stroke: press time and guest memory; then reopened in a fresh instance.
# Full rows go to 🗑️generated/pencil-<strokes>x<samples>.log; one summary line per series is printed. One bench at a time.
cd "${0:A:h}"
for strokes in ${@:-20 100 300}; do
  for samples in 80 400; do
    log=🗑️generated/pencil-${strokes}x${samples}.log
    env MEM=1 QUIET=1 EACH=1 SERIES=$strokes:$samples CAP=${CAP:-on} TRACE=off LIMIT_S=${LIMIT_S:-3600} timeout ${LIMIT_S:-3600} node --experimental-wasm-jspi bench.mjs > $log 2>&1
    code=$?
    rm -rf 🗑️generated/variant-* 2>/dev/null
    print -r -- "$strokes×$samples exit=$code $(awk '/^STROKE/ {split($0,a,/press=|s memory=|MiB/); if (a[2]+0>worst) worst=a[2]+0; drawn++; mem=a[3]} END {printf "drawn=%d worstPress=%.2fs memory=%sMiB", drawn, worst, mem}' $log) | $(grep -E '^SERIES (segments|ok|reopened|FAILED)|^AFTER|BENCH LIMIT' $log | grep -v '^SERIES segments' | cut -c1-220 | tr '\n' ' ')"
  done
done
