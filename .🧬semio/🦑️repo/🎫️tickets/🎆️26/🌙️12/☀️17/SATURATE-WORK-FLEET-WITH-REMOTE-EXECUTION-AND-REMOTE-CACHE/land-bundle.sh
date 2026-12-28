#!/bin/bash
# 🧺️ Lands several stages as one tool change: first every dry run, and only when all are clean every write, in the order given.
# Usage: land-bundle.sh [--write] "<stage> [option of apply-stage.py]…" …
cd /Users/ueli/Documents/semio || exit 2
HERE="$(cd "$(dirname "$0")" && pwd)"; W=""; [ "$1" = "--write" ] && { W=1; shift; }
bad=0
for row in "$@"; do set -- $row; s=$1; shift
 out=$(python3 -I "$HERE/apply-stage.py" "$s" "$@" 2>&1); if echo "$out" | grep -q '^dry run, nothing written'; then echo "ok    $s"; else echo "STOP  $s: $(echo "$out" | tail -3 | cut -c1-300)"; bad=1; fi
 rows+=("$row")
done
[ $bad = 0 ] || { echo "nothing written"; exit 1; }
[ -n "$W" ] || { echo "all dry runs clean, nothing written"; exit 0; }
for row in "${rows[@]}"; do set -- $row; s=$1; shift
 python3 -I "$HERE/apply-stage.py" "$s" "$@" --write 2>&1 | tail -1 | cut -c1-220; [ "${PIPESTATUS[0]}" = 0 ] || { echo "STOP at $s; later ones not written"; exit 3; }
done
