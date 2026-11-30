#!/bin/zsh
# usage (cwd = checkout): slot.sh take|drop; takes a free proof slot of six (stale after 30 min), prints its name
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
P="$T/wave-1127/proof-slots";M="$T/🧰️scripts/H315/slot.mine"
if [ "$1" = drop ]; then [ -f "$M" ] && rm -r "$P/$(cat $M)"; rm -f "$M"; exit 0; fi
end=$(( $(date +%s) + 3600 ))
while [ $(date +%s) -lt $end ]; do
  for n in 1 2 3 4 5 6; do
    d="$P/slot-$n"
    if [ -d "$d" ]; then at=$(sed -n 2p "$d/owner" 2>/dev/null); [ -n "$at" ] && [ $(( $(date +%s) - at )) -gt 1800 ] && rm -r "$d"; fi
    if mkdir "$d" 2>/dev/null; then printf 'H315\n%s\n' "$(date +%s)" > "$d/owner"; echo slot-$n > "$M"; echo slot-$n; exit 0; fi
  done
  sleep 60
done
exit 1
