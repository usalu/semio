#!/bin/zsh
# usage: sizes.sh <MAKE> [DUP]  — one picture-free drawing: make, save, reopen; prints made and reopen lines.
cd "${0:A:h}"
out=$(MAKE=$1 DUP=${2:-} CAP=on OP_LIMIT_S=${OP_LIMIT_S:-60} LIMIT_S=${LIMIT_S:-150} TRACE=off timeout 170 node --experimental-wasm-jspi bench.mjs 2>&1)
rm -rf 🗑️generated/variant-* 2>/dev/null
print -r -- "$1 dup=${2:-0} | $(print -r -- $out | grep -E '^MADE|^REOPEN|BENCH LIMIT|fault=' | sed -E 's/^MADE [^ ]+ dup=[0-9]+ //' | tr '\n' ' ' | cut -c1-420)"
