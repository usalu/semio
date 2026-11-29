#!/bin/zsh
# usage (cwd = checkout): chain4.sh : the worker-only proofs of H199 one after the other, each in its own proof slot: cumulative typecheck windows (H92 + stage-2, then stage-1), overlay test runs of both, the native lanes
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
zsh "$T/🧰️scripts/H199/tc.sh" "$G/tc-h92-2" "$SP/H199/stage-H92-2"
zsh "$T/🧰️scripts/H199/tc.sh" "$G/tc-stage1" "$SP/H191/stage-1"
cat "$G/tests92.txt" > "$G/tests92b.txt"
echo "$B/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts" >> /dev/null
python3 "$T/🧰️scripts/H172/make-cum-proof.py" "$T/🧰️scripts/H199/proof92" "$G/tests92.txt" "$SP/H199/stage-H92-2" > "$G/proof92.files"
zsh "$T/🧰️scripts/H199/prove.sh" "$G/p92.jsonl" 5400 "$G/proof92.files"
rm -rf "$T/🧰️scripts/H199/proof92"
zsh "$T/🧰️scripts/H199/make-proof.sh" > /dev/null
zsh "$T/🧰️scripts/H199/prove.sh" "$G/p1.jsonl" 5400 "$G/proof1.files"
rm -rf "$T/🧰️scripts/H199/proof1"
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
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  bun "$T/🧰️scripts/H199/native-lanes.ts" "$SP/H191/stage-1" "🧰️framework/🔨️modules/⏳️async/🛑️cancel/🎟️admission/🧪️tests/resident-root.rs" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go" > "$G/native.txt" 2>&1 && break
  grep -q '"unavailable"' "$G/native.txt" || break
  sleep 45
done
echo "exit $?" > "$G/native.txt.status"
rm -r "$P/slot-$slot"
echo done > "$G/chain4.status"
