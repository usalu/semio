#!/bin/zsh
# usage: [TOOL= AT=on SNAP=off] press.sh <pencil|svg|svgfill>:<points>  — one drawing, then two presses; prints time and guest memory per press.
cd "${0:A:h}"
log=🗑️generated/press-$$.log
env MEM=1 QUIET=1 PRESS=$1 SHOW_PATH=1 CAP=on TRACE=off LIMIT_S=200 timeout 210 node --experimental-wasm-jspi bench.mjs > $log 2>&1
code=$?
print -r -- "exit=$code $(grep -E '^MEMORY|^PRESS|^SETTING|BENCH LIMIT|^Error' $log | cut -c1-700 | sed -E "s/ head=.*//")"
rm -rf 🗑️generated/variant-* $log
