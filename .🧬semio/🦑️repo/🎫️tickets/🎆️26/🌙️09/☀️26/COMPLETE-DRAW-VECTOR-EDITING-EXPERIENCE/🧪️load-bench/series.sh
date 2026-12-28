#!/bin/zsh
# usage: series.sh <strokes> <points> [calm|fast] [each]  — draw real pencil strokes in one instance; prints where it fails.
cd "${0:A:h}"
log=🗑️generated/series-$$.log
env MEM=1 QUIET=1 SERIES=$1:$2 PACE=${3:-calm} ${4:+EACH=1} CAP=on TRACE=off LIMIT_S=280 timeout 290 node --experimental-wasm-jspi bench.mjs > $log 2>&1
code=$?
print -r -- "$1x$2 ${3:-calm} exit=$code | $(grep -E '^STEP|^STROKE|^SERIES|^AFTER|BENCH LIMIT|retained value|worker fault' $log | grep -v '^ ' | cut -c1-520)"
rm -rf 🗑️generated/variant-* $log
