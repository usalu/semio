#!/bin/zsh
# usage (cwd = checkout): chain2.sh : after chain1: the cumulative land typecheck of the final state (s2, H205, H92, stage-2 and stage-1 merged), the Rust and Go lanes through the production envelope, the runner law and the main test on the final state
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H228"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
while [ ! -f "$G/chain1.status" ]; do sleep 30; done
python3 "$T/🧰️scripts/H228/make-cum.py" "$SP/H228/cum-chain" "$SP/H203/s2" "$SP/H228/stage-H205" "$SP/H228/stage-H92" "$SP/H228/stage-2" > "$G/cum.out" 2>&1
python3 "$T/🧰️scripts/H228/merge-over.py" "$SP/H228/cum-chain" "$SP/H228/stage-1" "$SP/H228/cum-all" >> "$G/cum.out" 2>&1
for r in $(seq 1 20); do rm -f "$G/tcAll"; zsh "$T/🧰️scripts/H228/tc.sh" "$G/tcAll" "$SP/H228/cum-all"; [ -f "$G/tcAll" ] && grep -q '"kind":"ran"' "$G/tcAll" && break; sleep 60; done
for attempt in $(seq 1 40); do
  slot=""
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -z "$slot" ] && { sleep 60; continue; }
  printf 'H228\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
  bun "$T/🧰️scripts/H228/native-lanes.ts" "$SP/H228/stage-1" "🧰️framework/🔨️modules/⏳️async/🛑️cancel/🎟️admission/🧪️tests/resident-root.rs" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go" > "$G/native.txt" 2>&1; code=$?
  rm -r "$P/slot-$slot"
  grep -q '"unavailable"' "$G/native.txt" || { echo "exit $code" > "$G/native.txt.status"; break; }
  sleep 90
done
printf '%s\n' "$B/🧭️runner/🧪️tests/🟦️.ts" "$B/🧪️tests/🟦️.ts" > "$G/tests-all.txt"
zsh "$T/🧰️scripts/H228/sweep.sh" cum-all "$G/tests-all.txt" ALL
echo done > "$G/chain2.status"
