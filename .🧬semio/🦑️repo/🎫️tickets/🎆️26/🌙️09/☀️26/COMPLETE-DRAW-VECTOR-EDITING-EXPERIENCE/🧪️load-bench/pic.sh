#!/bin/zsh
# usage: pic.sh <picture> [PAUSE_MS] [loan fuel] [PATIENCE_MS]  — import a picture, save, reopen; prints variant, size and reopen lines. Needs the env-reading poll pause and patience in 🗑️generated/host.mjs.
cd "${0:A:h}"
if [[ -n ${3:-} ]]; then lend=(CAP= LOAN=$3); else lend=(CAP=on); fi
out=$(env $lend PICTURE=$1 PAUSE_MS=${2:-32} PATIENCE_MS=${4:-15000} OP_LIMIT_S=90 LIMIT_S=170 TRACE=off timeout 180 node --experimental-wasm-jspi bench.mjs 2>&1)
rm -rf 🗑️generated/variant-* 2>/dev/null
print -r -- "${1:t} pause=${2:-32} loan=${3:-cap1M} patience=${4:-15000} | $(print -r -- $out | grep -E '^variant|^PICTURE|^REOPEN|BENCH LIMIT|^SET' | sed -E 's/layers=\[[^]]*\]//; s/fuel=[0-9]+//' | cut -c1-330 | tr '\n' ' ')"
