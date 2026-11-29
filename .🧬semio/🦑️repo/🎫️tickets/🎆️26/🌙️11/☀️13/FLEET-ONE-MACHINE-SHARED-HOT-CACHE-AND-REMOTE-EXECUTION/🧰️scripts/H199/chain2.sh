#!/bin/zsh
# usage (cwd = checkout): chain2.sh <pid-to-wait-for> : after that process ends, the fleet gate check of H191/stage-1 and then the native lanes through the staged runner, each in its own proof slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
while kill -0 "$1" 2>/dev/null; do sleep 20; done
zsh "$T/🧰️scripts/H199/gate.sh" "$G/check-stage1.txt" "$SP/H191/stage-1" "$SP/H191/stage-1"
slot=""
for try in $(seq 1 180); do
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && exit 3
printf 'H199\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
bun "$T/🧰️scripts/H199/native-lanes.ts" "$SP/H191/stage-1" "🧰️framework/🔨️modules/⏳️async/🛑️cancel/🎟️admission/🧪️tests/resident-root.rs" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go" > "$G/native.txt" 2>&1
echo "exit $?" > "$G/native.txt.status"
rm -r "$P/slot-$slot"
