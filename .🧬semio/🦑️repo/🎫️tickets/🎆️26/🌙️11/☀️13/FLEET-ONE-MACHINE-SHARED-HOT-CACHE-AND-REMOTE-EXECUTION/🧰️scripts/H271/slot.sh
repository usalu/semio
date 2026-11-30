#!/bin/zsh
# usage (cwd = checkout): slot.sh take|drop <minutes>; takes a free proof slot (stale after 30 min), prints its number
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/proof-slots"
if [ "$1" = drop ]; then rm -r "$T/$(cat $T/../../🧰️scripts/H271/slot.mine)"; rm -f "$T/../../🧰️scripts/H271/slot.mine"; exit 0; fi
end=$(( $(date +%s) + $2 * 60 ))
while [ $(date +%s) -lt $end ]; do
  for n in 1 2 3 4; do
    d="$T/slot-$n"
    if [ -d "$d" ]; then at=$(sed -n 2p "$d/owner" 2>/dev/null); [ -n "$at" ] && [ $(( $(date +%s) - at )) -gt 1800 ] && rm -r "$d"; fi
    if mkdir "$d" 2>/dev/null; then printf 'H271\n%s\n' "$(date +%s)" > "$d/owner"; echo slot-$n > "$T/../../🧰️scripts/H271/slot.mine"; echo slot-$n; exit 0; fi
  done
  sleep 60
done
exit 1
