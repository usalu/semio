#!/bin/zsh
# 🏁️ h1 harness reruns on ports 9546-9549 (9533-9539 belong to the full acceptance): interactions + cancel-load (actions preload), docs/steps/history/world/machines-metal via run-actions.sh.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; cd $T
r() { LIGHT=1 PRELOAD_FILE=actions-preload.js TAG=$1 SCENARIO=$2 BIDI_PORT=$3 ./run-forest-render.sh; }
r h1-interactions process-interactions.json 9546 &
V=h1 PAIRS="docs:9547" ./run-actions.sh; wait
r h1-cancel-load process-cancel-load.json 9546 &
V=h1 PAIRS="steps:9547" ./run-actions.sh; wait
V=h1 PAIRS="history:9546 world:9547" ./run-actions.sh
V=h1 PAIRS="machines-metal:9546" ./run-actions.sh
