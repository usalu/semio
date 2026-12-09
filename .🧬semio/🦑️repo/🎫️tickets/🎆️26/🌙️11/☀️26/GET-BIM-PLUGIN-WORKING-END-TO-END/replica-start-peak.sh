#!/bin/sh
out="$1"; first=$(pgrep -f "boot-child run" | head -1); : > "$out"
echo "$(date +%T) watching pid $first" >> "$out"
i=0; while [ $i -lt 720 ]; do cur=$(pgrep -f "boot-child run" | head -1); [ -n "$cur" ] && [ "$cur" != "$first" ] && break; sleep 5; i=$((i+1)); done
[ "$cur" = "$first" ] && { echo "$(date +%T) no restart within 60 min" >> "$out"; exit 0; }
echo "$(date +%T) restarted: new pid $cur (old $first)" >> "$out"
for w in 20 40 60 120 300 600; do sleep $w; echo "$(date +%T) +${w}s $(vmmap --summary $cur 2>/dev/null | grep -E '^Physical footprint' | tr -s ' ' | tr '\n' ' ') budget=$(python3 -c "import json;print(json.load(open('.cache/f/boot/beat.json'))['memory']['budgetMegabytes'])" 2>/dev/null) lag=$(python3 -c "import json;print(json.load(open('.cache/f/boot/beat.json'))['lagMs'])" 2>/dev/null)" >> "$out"; done
