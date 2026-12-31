#!/bin/bash
# 🎞️ m14: every sheet of a plant, most telling first. Usage: batch.sh <asset> [first-stage-for-snow]
here="$(cd "$(dirname "$0")" && pwd)"; a="$1"; snow="$2"
run() { "$here/run.sh" "$a" sheet --bare "$@" | tail -1; }
run --scale 50 --viewpoint elevation --width 3200
run --scale 50 --viewpoint front --width 2600
run --scale 50 --viewpoint axonometric --width 2600
run --scale 50 --viewpoint plan --width 2600
run --scale 50 --viewpoint elevation --stages "$snow" --snow 1 --width 1000
for s in 100 200 500; do run --scale $s --viewpoint elevation --width 2000; run --scale $s --viewpoint plan --width 2000; done
run --scale 50 --viewpoint elevation --style aquarell --width 2400
run --scale 50 --viewpoint elevation --stages "$snow" --drought 1 --width 1000
run --scale 50 --viewpoint elevation --stages "$snow" --frost 1 --width 1000
