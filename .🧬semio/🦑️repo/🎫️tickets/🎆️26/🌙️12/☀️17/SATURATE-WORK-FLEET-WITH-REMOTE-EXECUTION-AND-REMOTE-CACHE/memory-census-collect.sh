#!/bin/sh
# Usage: memory-census-collect.sh <out-dir> <minutes> <origin>...  (run from the checkout root; retries each worker until it admits the census)
here=$(dirname "$0"); out=$1; end=$(( $(date +%s) + $2 * 60 )); shift 2
for w in "$@"; do
  ( while [ "$(date +%s)" -lt "$end" ]; do
      repo fleet run --on "$w" --memory=512 --seconds=120 test-file "$here/memory-census.test.ts" --language=en >"$out/$w.census.txt" 2>&1
      grep -q '@@END' "$out/$w.census.txt" && break
      grep -E '^g1-m[0-9]+: declined' "$out/$w.census.txt" >>"$out/$w.refusals.txt"
      sleep 25
    done ) &
done
wait
