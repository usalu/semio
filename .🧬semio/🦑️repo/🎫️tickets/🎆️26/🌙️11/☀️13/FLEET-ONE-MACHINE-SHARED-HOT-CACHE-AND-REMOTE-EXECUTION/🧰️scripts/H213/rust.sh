#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; G="$T/wave-1127/🗑️generated/H213"
slot=""
for i in $(seq 1 90); do
  for n in 1 2 3 4; do mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }; done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$G/rust.status"; exit 1; }
printf 'H213\n%s\n' $(date +%s) > "$P/slot-$slot/owner"
for a in 1 2 3 4 5 6; do
  bun "$T/🧰️scripts/H199/native-lanes.ts" /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H184/stage-A "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🦀️.rs" > "$G/rust.out" 2>&1; rc=$?
  echo "attempt $a rc $rc" >> "$G/rust.status"; [ $rc -eq 0 ] && break; grep -q '"kind": "local"\|no-idle' "$G/rust.out" || break; sleep 60
done
rm -r "$P/slot-$slot"; echo done >> "$G/rust.status"
