#!/bin/sh
# Runs only the two failing bim model crates. Usage: lifecycle-stall-run.sh <n>
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
cd "$ROOT/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model" || exit 2
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -j 2 -p semio-s-artifact-bim-model-gestures-tests -p semio-s-artifact-bim-model-v1 --lib > "$T/lifecycle-stall-$1.log" 2>&1
echo "exit $?" >> "$T/lifecycle-stall-$1.log"
