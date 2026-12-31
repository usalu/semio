#!/bin/sh
# usage: m21-chain-3.sh <stage> ; g1-m21 alone (order of the main session, 31 December, 00:55): puzzle 2D with the stage, which compiles the glTF snapshot root that breaks on live on its way, energy's two crates, then the rest of m21-chain-2.sh. Same rules as m21-chain.sh.
C="$(cd "$(dirname "$0")" && pwd)"; S="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/start-when-free.py"; cd "${C%/.🧬semio/*}" || exit 9
say() { echo "$(date +%T) $*"; }
part() { n="$1"; i=1; while :; do say "$n waits, try $i"; python3 -I "$S" g1-m21 2048 480 -- sh "$C/worker-fresh.sh" "$n" g1-m21 "$2" "$3" "$4" $5; r=$?; say "$n EXIT $r"; case $r in 2) [ $i -ge 3 ] && return 2; i=$((i+1));; 3|4) say "STOP after $n"; exit $r;; *) return $r;; esac; done; }
P="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d"
part puzzle-8 tests "$P" semio-s-artifact-puzzle-2d-unit-tests "--stage=$1"
part energy-9 lib "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model" semio-s-artifact-energy-model-editor,semio-s-artifact-energy-model-snapshot "--stage=$1"
SKIP=vcs-live-1 exec sh "$C/m21-chain-2.sh"
