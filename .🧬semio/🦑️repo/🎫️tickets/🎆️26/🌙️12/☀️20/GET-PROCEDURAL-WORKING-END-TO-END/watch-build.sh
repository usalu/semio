#!/bin/bash
# 👀️ Prints stage changes, new faults, a progress line every ten minutes and high swap of the component build. Usage: watch-build.sh <log>
log="$1"; folder="$(dirname "$log")"; name="$(basename "$log")"; seen=0; previous=""; beat=0
while true; do
  count=$(($(wc -l < "$log" 2>/dev/null || echo 0)))
  if [ "$count" -lt "$seen" ]; then seen=0; fi
  if [ "$count" -gt "$seen" ]; then tail -n +$((seen + 1)) "$log" | grep -E 'DESCRIBE|COMPONENTS|GRANT|START|EXIT|BLOCKED|CONTINUE'; seen=$count; fi
  newest="$(find "$folder" -maxdepth 1 \( -name "$name.describe.*" -o -name "$name.components.*" -o -name "$name.run.*" \) -print0 | xargs -0 ls -t 2>/dev/null | head -1)"
  if [ -n "$newest" ]; then
    fault="$(grep -E '^error(\[|:)|warden cancelled|Capacity execution failed' "$newest" | tail -1 | cut -c1-300)"
    if [ -n "$fault" ] && [ "$fault" != "$previous" ]; then echo "FAULT $fault"; previous="$fault"; fi
    beat=$((beat + 1)); [ $((beat % 40)) = 0 ] && { grep 'native-build\]' "$newest" || tail -1 "$newest"; } | tail -1 | cut -c1-220
  fi
  swap="$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')"; [ "${swap:-0}" -gt 5000 ] && echo "SWAP $swap MB"
  sleep 15
done
