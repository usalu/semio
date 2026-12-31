#!/bin/sh
# usage: m17-chain.sh <stage> <digest of the sent energy folder> <digest of the sent puzzle folder> ; g1-m17 through first-free.py (word of remote-cache-exec, 31 December, 02:10): puzzle 2D first, it compiles the broken glTF crate on its way, energy's editor and snapshot, then the five crates of the system that match every canonical text, with their tests, both with the stage, one after the other. A refusal (2) or no room within an hour (3) is tried again, three times a job at most; a refusal by the mark itself ends the chain.
# rule of remote-cache-exec (31 December, 04:07): no job through a lifted mark whose source is not in the store. First call `cargo carried --source=<folder>` once while the mark is ON (refused with exit 2, but the source is sent and the log names its digest), then start through first-free.py with --source=<digest>.
C="$(cd "$(dirname "$0")" && pwd)"; F="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/first-free.py"; G="$C/🗑️generated"; L="$HOME/.local/share/semio/rce-logs/20261231"; H="$HOME/.local/share/semio"; cd "${C%/.🧬semio/*}" || exit 9
say() { echo "$(date +%T) $*"; }
part() { n="$1"; shift; i=1; while :; do say "$n waits for g1-m17, try $i"; python3 -I "$F" 60 "$L/$n.log" -- "$@"; r=$?; say "$n EXIT $r"; [ $r = 2 ] && tail -6 "$G/$n-check.log" | grep -q "excluded by drained" && { say "STOP after $n: refused by the mark"; exit 2; }; case $r in 2|3) [ $i -ge 3 ] && return; i=$((i+1));; 4|5) say "STOP after $n"; exit $r;; *) return;; esac; done; }
part puzzle-8 sh "$C/worker-check.sh" puzzle-8 "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d" semio-s-artifact-puzzle-2d-unit-tests tests @MACHINE@ "$3"
part energy-8 sh "$C/worker-check.sh" energy-8 "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model" semio-s-artifact-energy-model-editor,semio-s-artifact-energy-model-snapshot lib @MACHINE@ "$2"
O=semio-os-flow-vcs,semio-os-store-one-item-operation-wire,semio-os-kernel-neural-engine,semio-framework-artifact-space-collection,semio-framework-artifact-space-space
[ -d "$H/os-8-folder" ] || nice -n 19 python3 -I "$C/crate-folder.py" . "$O" "$H/os-8-folder" "--stage=$1" --tests > "$G/folder-os-8.log" 2>&1 || { say "os-8 folder refused"; tail -3 "$G/folder-os-8.log"; exit 6; }
part os-8 sh "$C/worker-check.sh" os-8 . "$O" tests @MACHINE@
say "m17 chain ended"
