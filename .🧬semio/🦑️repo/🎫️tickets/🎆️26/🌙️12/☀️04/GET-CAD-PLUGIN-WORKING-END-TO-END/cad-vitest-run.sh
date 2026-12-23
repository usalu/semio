#!/bin/sh
# Runs one CAD test file and prints its failures grouped: sh cad-vitest-run.sh <file> <name> [config], from the repo root.
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
config=${3:-"✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts"}
rm -f "$T/🗑️generated/ts-$2.json"
sh "$T/cad-vitest-native.sh" "$config" "$1" --reporter=json --outputFile="$PWD/$T/🗑️generated/ts-$2.json" > "$T/🗑️generated/ts-$2.log" 2>&1
echo "exit $?"
python3 -I "$T/cad-vitest-summary.py" "$T/🗑️generated/ts-$2.json" 4 || tail -30 "$T/🗑️generated/ts-$2.log"
