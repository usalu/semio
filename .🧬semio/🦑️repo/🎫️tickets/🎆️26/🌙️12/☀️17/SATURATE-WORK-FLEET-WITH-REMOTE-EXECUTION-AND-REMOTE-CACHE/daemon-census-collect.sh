#!/bin/sh
# Usage: daemon-census-collect.sh <out-dir> <minutes> <origin>...  (run from the checkout root; retries each worker until it admits the census)
here=$(dirname "$0"); out=$1; end=$(( $(date +%s) + $2 * 60 )); shift 2
for w in "$@"; do
  ( while [ "$(date +%s)" -lt "$end" ]; do
      repo fleet run --on "$w" --memory=512 --seconds=120 test-file "$here/daemon-census-probe.ts" --language=en >"$out/$w.daemons.txt" 2>&1
      grep -q '@@END' "$out/$w.daemons.txt" && break
      grep -E '^g1-m[0-9]+: declined' "$out/$w.daemons.txt" >>"$out/$w.refusals.txt"
      sleep 25
    done ) &
done
wait
