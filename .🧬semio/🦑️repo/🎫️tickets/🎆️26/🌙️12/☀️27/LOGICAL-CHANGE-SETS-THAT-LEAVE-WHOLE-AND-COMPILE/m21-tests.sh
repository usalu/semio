#!/bin/sh
# usage: m21-tests.sh <pack-run-1|vcs-run-1|draw-run-1|energy-run-1> ; ONE of them per call: remote-cache-exec looks at the memory in between and gives the word for the next (31 December, 03:11); NEED=<MB> another start limit than 2,200; TRIES=<n> how often a refusal for memory may be repeated, 3; SENT=<digest> starts from a source that is already in the store (a refused try sends it and names the digest); g1-m21, after m21-chain-4.sh: the tests of what landed on 31 December with its tests only compiled, first pack JSON (glTF's encoding), then the vcs ledger, then the drawing scene.
C="$(cd "$(dirname "$0")" && pwd)"; S="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/start-when-free.py"; cd "${C%/.🧬semio/*}" || exit 9
while pgrep -f 'm21-chain-[24]\.sh' > /dev/null; do sleep 10; done
WANT="$1"; [ -n "$WANT" ] || exit 9
part() { n="$1"; [ "$n" = "$WANT" ] || return; i=1; while :; do echo "$(date +%T) $n waits, try $i"; START_STEP=10 python3 -I "$S" g1-m21 "${NEED:-2200}" 480 -- sh "$C/worker-test.sh" "$n" g1-m21 "$2" "$3" "$4"; r=$?; echo "$(date +%T) $n EXIT $r"; [ $r = 2 ] && [ $i -lt "${TRIES:-3}" ] || return; i=$((i+1)); done; }
part pack-run-1 "🧰️framework" semio-framework-pack-json-canonical,semio-framework-pack-json-tests "🧰️framework/🔨️modules/🎒️pack/🔤️json,🧰️framework/🔨️modules/🌱️value"
part vcs-run-1 . semio-os-vcs,semio-os-vcs-tests "🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs"
part draw-run-1 "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" semio-s-artifact-draw-drawing-scene,semio-s-artifact-draw-drawing-scene-canvas-output,semio-s-artifact-draw-drawing-scene-mounted "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards"
part energy-run-1 "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model" semio-s-artifact-energy-model-editor "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
