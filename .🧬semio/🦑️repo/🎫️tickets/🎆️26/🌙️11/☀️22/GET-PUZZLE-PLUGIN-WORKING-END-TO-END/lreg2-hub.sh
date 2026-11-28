#!/usr/bin/env bash
cd /home/deck/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
L="$T/🗑️generated/lreg2-hub"; mkdir -p "$L"; s=$(date +%s)
LREG_BASE="$T/🗑️generated/current-native-lreg" repo capacity run --memory=4500 -- timeout 20000 bash "$T/lreg-native.sh" "🌎️hub" -p semio-hub-puzzle --lib > "$L/hub.log" 2>&1
echo "hub-lib exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
