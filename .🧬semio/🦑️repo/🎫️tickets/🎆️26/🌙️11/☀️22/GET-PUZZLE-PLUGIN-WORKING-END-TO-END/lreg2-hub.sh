#!/usr/bin/env bash
cd /home/deck/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
L="$T/🗑️generated/lreg2-hub"; mkdir -p "$L"; s=$(date +%s)
SEMIO_NATIVE_REFRESH_LOCK=1 LREG_BASE="$T/🗑️generated/current-native-lreg" repo capacity run --memory=4500 -- timeout 20000 bash "$T/lreg-native.sh" "🌎️hub" -Z profile-rustflags --config 'profile.test.package."semio-hub-puzzle".rustflags=["-Zno-parallel-backend"]' -p semio-hub-puzzle --lib > "$L/hub.log" 2>&1
echo "hub-lib exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
