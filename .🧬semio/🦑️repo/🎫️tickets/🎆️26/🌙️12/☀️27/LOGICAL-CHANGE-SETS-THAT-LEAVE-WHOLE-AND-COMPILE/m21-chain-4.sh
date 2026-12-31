#!/bin/sh
# usage: m21-chain-4.sh ; g1-m21, after m21-chain-2.sh has ended: energy's editor with energy-editor-builds-stage (order of the main session, 31 December, 03:02). Same rules as m21-chain.sh.
C="$(cd "$(dirname "$0")" && pwd)"; S="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/start-when-free.py"; cd "${C%/.🧬semio/*}" || exit 9
while pgrep -f 'm21-chain-2\.sh' > /dev/null; do sleep 10; done
i=1; while :; do echo "$(date +%T) energy-10 waits, try $i"; python3 -I "$S" g1-m21 2048 480 -- sh "$C/worker-fresh.sh" energy-10 g1-m21 lib "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model" semio-s-artifact-energy-model-editor --stage=energy-editor-builds-stage; r=$?; echo "$(date +%T) energy-10 EXIT $r"; [ $r = 2 ] && [ $i -lt 3 ] || break; i=$((i+1)); done
