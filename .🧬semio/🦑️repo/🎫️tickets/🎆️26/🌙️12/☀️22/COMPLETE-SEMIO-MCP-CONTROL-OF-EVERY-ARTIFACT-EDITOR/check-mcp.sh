#!/bin/sh
# 🌉️ Checks every MCP crate with its tests: sh check-mcp.sh <round>
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; L="$T/🗑️generated/shared/native-$1-mcp.log"
sh "$T/native-cargo.sh" check --offline --keep-going --jobs 5 --tests $(grep semio-os-mcp "$T/crates-framework.txt" | sed 's/^/-p /') > "$L" 2>&1; echo "exit $?"
python3 "$T/errors.py" "$L"
