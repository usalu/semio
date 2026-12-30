#!/bin/sh
# 📏️ Measures, one after the other and only below load 70, how many bytes each old overlay holds alone, and keeps the order file of overlays-two-lanes.ts sorted by it, the largest first. Reads only.
cd "$(dirname "$0")" || exit 1; G="🗑️generated"
for o in "$@"; do
 while [ "$(sysctl -n vm.loadavg | awk '{print int($2)}')" -gt 70 ]; do sleep 20; done
 [ -d "$HOME/.l/3f08/$o" ] || continue
 nice -n 19 python3 private-bytes.py 900 "$HOME/.l/3f08/$o" >> "$G/overlay-sizes.txt" 2>/dev/null
 { cat "$G/private-whole.txt" "$G/overlay-sizes.txt"; } | grep " whole " | awk '{for(i=1;i<=NF;i++) if($i=="private") print $(i+2), $1}' | sort -rn | awk '{n=split($2,p,"/"); print p[n]}' > "$G/overlay-order.new" && mv "$G/overlay-order.new" "$G/overlay-order.txt"
done
