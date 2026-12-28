#!/bin/zsh
# usage: [LOAN=N] sweep.sh <label> <STOCK> <archive>…  — one line per file: label, file, seconds, turns, outcome.
cd "${0:A:h}"
label=$1 stock=$2; shift 2
for f in "$@"; do
  out=$(STOCK="$stock" LIMIT_S=${LIMIT_S:-90} TRACE=off timeout 120 node --experimental-wasm-jspi bench.mjs "$f" 2>&1)
  print -r -- "$label	${f:t}	$(print -r -- $out | grep -oE '^RESULT [A-Za-z]+ after [0-9.]+s|BENCH LIMIT reached' | head -1)	$(print -r -- $out | grep -oE '^TALLY .*' | head -1)"
done
