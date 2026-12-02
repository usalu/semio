#!/bin/sh
# One crate at a time, one job. Usage: lifecycle-stall-run1.sh <n> <crate> [--lib]
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
cd "$ROOT/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model" || exit 2
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -j 1 -p "$2" $3 > "$T/lifecycle-stall-$1.log" 2>&1
echo "exit $?" >> "$T/lifecycle-stall-$1.log"
