#!/bin/zsh
# usage: comb.sh <points> <copies>  — one path of <points>, duplicated <copies> times, combined into one compound path, saved and reopened.
cd "${0:A:h}"
out=$(COMBINE=1 MAKE=paths:1:$1 DUP=$2 CAP=on TRACE=off OP_LIMIT_S=60 LIMIT_S=150 timeout 160 node --experimental-wasm-jspi bench.mjs 2>&1)
rm -rf 🗑️generated/variant-* 2>/dev/null
print -r -- "points=$1 copies=$2 total=$(( $1 * ($2 + 1) )) | $(print -r -- $out | grep -E '^MADE|^REOPEN|BENCH LIMIT' | sed -E 's/^MADE [^ ]+ dup=[0-9]+ //' | cut -c1-90 | tr '\n' ' ')"
