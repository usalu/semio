#!/bin/bash
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
for f in "$@"; do
  d=$(dirname "$f"); b=$(basename "$f")
  out=$(cd "$d" && timeout 280 $BUN test "./$b" 2>&1); rc=$?
  echo "== $f rc=$rc $(echo "$out" | grep -E '^ *[0-9]+ (pass|fail)' | tr '\n' ' ')"
  [ $rc -ne 0 ] && echo "$out" | grep -E "^\(fail\)|error:" | head -6
done
