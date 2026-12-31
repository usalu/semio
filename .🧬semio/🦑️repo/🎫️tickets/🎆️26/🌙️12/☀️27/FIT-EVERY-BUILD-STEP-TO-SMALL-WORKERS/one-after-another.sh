#!/bin/sh
# 🧺 one-after-another.sh <result folder> <test file>...: runs each file in its own bun process inside ONE booking (started by parallel-stage-test.sh through bounded.py), one line per file.
out="$1"; shift; worst=0
for f in "$@"; do n=$(printf '%s' "$f" | shasum | cut -c1-12); [ -f "$out/$n.exit" ] && continue
python3 -I "$(dirname "$0")/sync_age.py" --breathe
"$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 120000 "./$f" >"$out/$n.log" 2>&1; c=$?; echo "$c" >"$out/$n.exit"
{ echo "[check] exit $c, $(grep -Eo '^ *[0-9]+ (pass|fail|skip)' "$out/$n.log" | tr -s ' \n' ' ')$f"; grep -E '^\(fail\)' "$out/$n.log" | cut -c1-220; } >"$out/$n.line"; cat "$out/$n.line" >>"$out/result.txt"; [ "$c" -gt "$worst" ] && worst=$c; done; exit "$worst"
