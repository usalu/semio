#!/bin/bash
# usage: runt.sh <test file relative to build library> ; runs bun test in the scratch run tree (stage overlaid), nice 10
S=$(cd "$(dirname "$0")" && pwd)
RB=$(python3 "$S/mkrun.py") || exit 1
F="$1"; shift
cd "$RB/$(dirname "$F")" && SEMIO_WATCHDOG_DIR=/private/tmp/h118-watch-$$ nice -n 10 ~/.bun/bin/bun test --timeout 180000 "./$(basename "$F")" "$@" 2>&1 | tail -${TAIL:-40}
