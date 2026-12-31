#!/bin/sh
# usage: m21-chain-2.sh ; g1-m21 alone, after m21-chain.sh has ended (order of the main session, 31 December, 00:24): the five crates of the system that match every canonical text with their tests and gltf-names-stage, the 2 vcs crates with their tests on live's text and with m22-joined-2-stage, then the tests of the three drawing crates. Type-check only: `cargo carried` runs no tests. Same rules as m21-chain.sh; NOT_BEFORE=<ddHHMM> waits until then, SKIP="<name> …" leaves parts out.
C="$(cd "$(dirname "$0")" && pwd)"; S="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/start-when-free.py"; cd "${C%/.🧬semio/*}" || exit 9
while pgrep -f 'm21-chain\.sh' > /dev/null; do sleep 10; done
while [ "$(date +%d%H%M)" -lt "${NOT_BEFORE:-0}" ]; do sleep 10; done
say() { echo "$(date +%T) $*"; }
part() { n="$1"; case " $SKIP " in *" $n "*) return;; esac; i=1; while :; do say "$n waits, try $i"; python3 -I "$S" g1-m21 2048 480 -- sh "$C/worker-fresh.sh" "$n" g1-m21 "$2" "$3" "$4" $5; r=$?; say "$n EXIT $r"; case $r in 2) [ $i -ge 3 ] && return; i=$((i+1));; 3|4) say "STOP after $n"; exit $r;; *) return;; esac; done; }
part os-8 tests . semio-os-flow-vcs,semio-os-store-one-item-operation-wire,semio-os-kernel-neural-engine,semio-framework-artifact-space-collection,semio-framework-artifact-space-space --stage=gltf-names-stage
part vcs-live-1 tests . semio-os-vcs,semio-os-vcs-tests
part vcs-stage-1 tests . semio-os-vcs,semio-os-vcs-tests --stage=m22-joined-2-stage
part draw-tests-1 tests "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" semio-s-artifact-draw-drawing-scene,semio-s-artifact-draw-drawing-scene-canvas-output,semio-s-artifact-draw-drawing-scene-mounted
say "chain 2 ended"
