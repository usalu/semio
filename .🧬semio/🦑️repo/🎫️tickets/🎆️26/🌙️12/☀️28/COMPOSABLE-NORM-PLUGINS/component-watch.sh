#!/bin/sh
# 👀 Copies every finished norm component aside and prints results, failures and low disk.
cd "$(dirname "$0")/../../../../../../.." || exit 1
N="$(dirname "$0")"; [ -d "$N" ] || N="$(echo .🧬semio/🦑️repo/🎫️tickets/*26/*12/*28/COMPOSABLE-NORM-PLUGINS)"
F="$N/🗑️generated/component-round.txt"; D="$N/🗑️generated/components"; last=${1:-0}; low=0
while :; do
  for w in .cache/b/r/m/u/l/*/t-*/wasm32-wasip2/debug/semio_hub_norm_*_component.wasm; do
    [ -f "$w" ] && [ "$w" -nt "$D/$(basename "$w")" ] && cp -cp "$w" "$D/" && echo "saved $(basename "$w")"
  done
  c=$(LC_ALL=C grep -aE '^== |^error(\[|:)|could not compile|No space left|memory.*refus' "$F" | cut -c1-200); n=$(printf '%s\n' "$c" | wc -l | tr -d ' ')
  [ "$n" -gt "$last" ] && printf '%s\n' "$c" | tail -n +$((last+1)) | head -8 && last=$n
  d=$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')
  [ "$d" -lt 7 ] && [ $low = 0 ] && echo "disk low ${d}GB" && low=1; [ "$d" -gt 9 ] && low=0
  pgrep -f 'component-round\.sh' >/dev/null || { echo "round ended"; exit; }
  sleep 20
done
