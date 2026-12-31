#!/bin/sh
# usage: worker-next.sh <drawing digest> <norm digest> <puzzle digest> ; waits until worker-portions.sh has ended, then the drawing workspace, norm's exactness test and puzzle's gesture test, one after the other through first-free.py (one compile job each). Exit 2 (turned away), 3, 4 or 5 stops the chain; a compile error does not.
C="$(cd "$(dirname "$0")" && pwd)"; F="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/first-free.py"; L="$HOME/.local/share/semio/rce-logs/20261230"; cd "${C%/.🧬semio/*}" || exit 9
say() { echo "$(date +%T) $*"; }
while pgrep -f 'worker-portions.sh' >/dev/null; do sleep 5; done
part() { n="$1"; shift; say "$n waits"; python3 -I "$F" 60 "$L/$n.log" -- "$@"; r=$?; say "$n EXIT $r"; case $r in 2|3|4|5) say "STOP after $n"; exit $r;; esac; }
part drawing sh "$C/draw-scene-check.sh" @MACHINE@ "$1"
part norm sh "$C/worker-check.sh" norm-7 "✏️s/🔌️plugins/📕️norm" semio-s-plugin-norm-io tests @MACHINE@ "$2"
part puzzle sh "$C/worker-check.sh" puzzle-7 "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d" semio-s-artifact-puzzle-2d-unit-tests tests @MACHINE@ "$3"
