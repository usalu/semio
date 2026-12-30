#!/bin/bash
# 📋️ logs.sh: the state of f02's proof runs: per log the first line and the findings.
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS/🗑️generated/f02"
for f in "$G"/proof*.log; do n=$(basename "$f" .log); if grep -q "pass finished" "$f"; then echo "== $n $(stat -f %Sm -t %H:%M "$f"): $(head -1 "$f" | cut -c1-120)"; [ "$1" = "-v" ] && grep -A"${2:-12}" "^rule findings" "$f" | cut -c1-230; else echo "== $n waiting"; fi; done
