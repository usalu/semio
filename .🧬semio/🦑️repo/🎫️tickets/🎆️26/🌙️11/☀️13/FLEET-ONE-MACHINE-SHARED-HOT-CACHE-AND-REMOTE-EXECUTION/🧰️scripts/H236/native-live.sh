#!/bin/zsh
# usage (cwd = checkout): chain4.sh : the Rust and Go lanes of SP/H236/stage-1 through the fleet gate port, retried while no worker answers
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H236"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
for attempt in $(seq 1 40); do
  slot=""
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -z "$slot" ] && { sleep 60; continue; }
  printf 'H236\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
  bun "$T/🧰️scripts/H236/native-lanes.ts" "$SP/H228/baseline" "🧰️framework/🔨️modules/⏳️async/🛑️cancel/🎟️admission/🧪️tests/resident-root.rs" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go" > "$G/native-live.txt" 2>&1; code=$?
  rm -r "$P/slot-$slot"
  grep -q '"unavailable"' "$G/native-live.txt" || { echo "exit $code" > "$G/native-live.txt.status"; break; }
  sleep 90
done
echo done > "$G/chain5.status"
