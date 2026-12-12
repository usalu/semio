#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
P=semio-s-artifact-process-process3d
for s in mutations harness; do "$T/native-tests-run.sh" "re-$s" -p "$P-$s" --no-fail-fast > "$T/🗑️generated/re-$s.sum" 2>&1; done
"$T/native-tests-run.sh" re-metal -p semio-s-plugin-process-metal --no-fail-fast > "$T/🗑️generated/re-metal.sum" 2>&1
"$T/native-tests-run.sh" re-oracle -p semio-s-plugin-process-catalog-json-oracle --no-fail-fast > "$T/🗑️generated/re-oracle.sum" 2>&1
echo done > "$T/🗑️generated/re-done"
