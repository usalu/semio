#!/bin/bash
# 🏁️ Ends my running build and starts a round: bash start-round.sh <round> <part …>
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
for entry in $(ls .cache/native-mcp/queue); do pid="${entry##*.}"; ps -o args= -p "$pid" | LC_ALL=C grep -q native-cargo && kill "$pid"; done; sleep 4
exec sh "$T/central-tests.sh" "$@"
