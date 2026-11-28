#!/bin/bash
# usage: runall.sh <test file relative to build library>... ; one bun test per file in the scratch run tree, one summary line each
S=$(cd "$(dirname "$0")" && pwd)
RB=$(python3 "$S/mkrun.py") || exit 1
export SEMIO_WATCHDOG_DIR=/private/tmp/h118-watch-all
for F in "$@"; do
 cd "$RB/$(dirname "$F")" || continue
 OUT=$(nice -n 10 ~/.bun/bin/bun test --timeout 120000 "./$(basename "$F")" 2>&1)
 P=$(echo "$OUT" | grep -E '^ *[0-9]+ pass' | tr -s ' '); X=$(echo "$OUT" | grep -E '^ *[0-9]+ fail' | tr -s ' ')
 echo "$F |$P |$X"
 if ! echo "$X" | grep -q ' 0 fail'; then echo "$OUT" | grep -E '^\(fail\)|error:' | head -8; fi
done
