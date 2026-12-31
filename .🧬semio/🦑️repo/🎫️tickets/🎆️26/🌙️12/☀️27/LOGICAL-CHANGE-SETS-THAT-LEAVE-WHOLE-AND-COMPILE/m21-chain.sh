#!/bin/sh
# usage: m21-chain.sh ; g1-m21 alone (word of remote-cache-exec, 30 December, 23:28): drawing, the 2 crates, norm, puzzle, one after the other, each through start-when-free.py (up to 480 minutes, 2,048 MB, publishing pass below 30 s). Exit 2 (turned away) is tried again, three times at most; 3 or 4 ends the chain.
C="$(cd "$(dirname "$0")" && pwd)"; S="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/start-when-free.py"; cd "${C%/.🧬semio/*}" || exit 9
say() { echo "$(date +%T) $*"; }
part() { n="$1"; i=1; while :; do say "$n waits, try $i"; python3 -I "$S" g1-m21 2048 480 -- sh "$C/worker-fresh.sh" "$n" g1-m21 "$2" "$3" "$4" $5; r=$?; say "$n EXIT $r"; case $r in 2) [ $i -ge 3 ] && return; i=$((i+1));; 3|4) say "STOP after $n"; exit $r;; *) return;; esac; done; }
part draw-7 lib "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" semio-s-artifact-draw-drawing-scene,semio-s-artifact-draw-drawing-scene-canvas-output,semio-s-artifact-draw-drawing-scene-mounted
part set2-7 lib . semio-os-vcs,semio-os-vcs-tests --stage=m22-joined-2-stage
part norm-7 tests "✏️s/🔌️plugins/📕️norm" semio-s-plugin-norm-io
part puzzle-7 tests "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d" semio-s-artifact-puzzle-2d-unit-tests
say "chain ended"
