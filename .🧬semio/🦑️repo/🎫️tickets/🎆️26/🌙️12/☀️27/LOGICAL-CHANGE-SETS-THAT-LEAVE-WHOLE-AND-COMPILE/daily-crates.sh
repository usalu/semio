#!/bin/sh
# usage: daily-crates.sh <days> ; every day at 05:40: do the Cargo.toml files of live name only what is there? Ends (and rings) at the first hit that is neither generated nor in crates-known.txt.
C="$(cd "$(dirname "$0")" && pwd)"; B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun; d=0
while [ $d -lt "$1" ]; do
  sleep $(( ( $(date -v5H -v40M -v0S +%s) - $(date +%s) + 86400 ) % 86400 + 1 ))
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 "$B" "$C/missing-crates.ts" "${C%/.🧬semio/*}" > "$C/🗑️generated/missing-crates.txt"
  grep " | " "$C/🗑️generated/missing-crates.txt" | grep -v "^manifests" | grep -v "🤖️generated" | grep -vxFf "$C/crates-known.txt" && exit 0
  d=$((d+1))
done
echo "no new hit in $1 days"
