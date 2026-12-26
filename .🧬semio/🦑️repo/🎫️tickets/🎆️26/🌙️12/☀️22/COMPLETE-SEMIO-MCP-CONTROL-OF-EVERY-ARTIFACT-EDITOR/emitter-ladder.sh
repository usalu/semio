#!/bin/sh
# 🪜️ emitter-build.sh with a growing request until the emitter is built: each step compiles what fits and leaves the rest to the next, so a request is never below its peak: sh emitter-ladder.sh <tree>
# A second argument starts the ladder at that request.
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/catalog"
for step in "512 380" "640 500" "900 750" "1200 1050" "1800 1600" "2600 2400"; do
  [ "${step%% *}" -ge "${2:-0}" ] || continue
  set -- $1 $step; echo "== request $2 MB, compiler limit $3 MB, $(date +%T)"
  sh "$T/emitter-build.sh" "$1" "$2" "$3" > "$L/emitter-$2.log" 2>&1; code=$?
  echo "exit $code, $(date +%T), build folder $(du -sh /Users/ueli/Documents/semio/.cache/native-mcp/models/b-next | cut -f1)"
  [ "$code" -ne 0 ] || exit 0
  grep -q 'rustc-gate:' "$L/emitter-$2.log" || { grep -a -A12 '^error' "$L/emitter-$2.log" | head -30; exit "$code"; }
done
exit 1
