#!/bin/zsh
# usage (cwd = checkout): chain9.sh : the worker-only proofs of H199 by the overlay method (the typecheck window and the proof overlays, each repeated until a worker ran it), the live baseline of the test files and the native lanes
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
tcstep(){ for r in $(seq 1 80); do rm -f "$1"; zsh "$T/🧰️scripts/H199/tc.sh" "$1" "$2"; [ -f "$1" ] && grep -q '"kind":"ran"' "$1" && return 0; sleep 60; done; return 1; }
teststep(){ for r in $(seq 1 80); do zsh "$T/🧰️scripts/H199/prove.sh" "$1" 5400 "$2"; python3 "$T/🧰️scripts/H199/complete.py" "$1" "$2" && return 0; sleep 60; done; return 1; }
tcstep "$G/tc-stage1c" "$SP/H191/stage-1"
tcstep "$G/tc-h92" "$SP/H199/stage-H92"
teststep "$G/pb.jsonl" "$G/list-base.txt"
python3 "$T/🧰️scripts/H172/make-cum-proof.py" "$T/🧰️scripts/H199/proof92" "$G/tests92.txt" "$SP/H199/stage-H92-2" > "$G/proof92.files"
teststep "$G/p92c.jsonl" "$G/proof92.files"
rm -rf "$T/🧰️scripts/H199/proof92"
python3 "$T/🧰️scripts/H172/make-cum-proof.py" "$T/🧰️scripts/H199/proof92a" "$G/tests92.txt" "$SP/H199/stage-H92" > "$G/proof92a.files"
teststep "$G/p92a.jsonl" "$G/proof92a.files"
rm -rf "$T/🧰️scripts/H199/proof92a"
zsh "$T/🧰️scripts/H199/make-proof.sh" > /dev/null
teststep "$G/p1c.jsonl" "$G/proof1.files"
rm -rf "$T/🧰️scripts/H199/proof1"
tcstep "$G/tc-h92-2b" "$SP/H199/stage-H92-2"
for attempt in $(seq 1 40); do
  slot=""
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -z "$slot" ] && { sleep 60; continue; }
  printf 'H199\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
  bun "$T/🧰️scripts/H199/native-lanes.ts" "$SP/H191/stage-1" "🧰️framework/🔨️modules/⏳️async/🛑️cancel/🎟️admission/🧪️tests/resident-root.rs" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go" > "$G/native.txt" 2>&1; code=$?
  rm -r "$P/slot-$slot"
  grep -q '"unavailable"' "$G/native.txt" || { echo "exit $code" > "$G/native.txt.status"; break; }
  sleep 90
done
echo done > "$G/chain9.status"
