#!/bin/sh
# usage: worker-portions.sh <digest of the drawing folder> <digest of the small set> ; first the drawing workspace, then the 2 crates of g1-m22's small set, one after the other, each through first-free.py (g1-m17 or g1-m21, whichever is free first, one compile job). Stops after exit 2 (turned away), 3, 4 or 5 of the first.
C="$(cd "$(dirname "$0")" && pwd)"; R="${C%/.🧬semio/*}"; F="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/first-free.py"; L="$HOME/.local/share/semio/rce-logs/20261230"; cd "$R" || exit 9
say() { echo "$(date +%T) $*"; }
say "drawing waits"; python3 -I "$F" 60 "$L/draw.log" -- sh "$C/draw-scene-check.sh" @MACHINE@ "$1"; r=$?; say "drawing EXIT $r"
case $r in 2|3|4|5) say "STOP, the small set is not started"; exit $r;; esac
say "small set waits"; python3 -I "$F" 60 "$L/set2.log" -- sh "$C/m22-set2.sh" "$2" @MACHINE@; r=$?; say "small set EXIT $r"; exit $r
