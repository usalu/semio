#!/bin/zsh
# usage (cwd = checkout): prove.sh <out.jsonl> <budget-seconds> : takes a proof slot, builds the proof overlay of stage-1, runs its test files on idle workers (parallelism 1), releases the slot, deletes the overlay
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
S="$T/🧰️scripts/H176"; P="$T/wave-1127/proof-slots"; out=$1; budget=$2; slot=""
for try in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo "no slot"; exit 3; }
printf 'H176\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
python3 "$S/make-proof.py" stage-1 "🧭️runner/🧪️tests/🟦️.ts" "🧪️tests/🟦️.ts" > "$out.files" || { rm -r "$P/slot-$slot"; exit 1; }
rm -f "$out"; sleep 35
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$S/offload-proof.ts" "$out" "$budget" 1 < "$out.files" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
rm -r "$P/slot-$slot"
rm -rf "$S/proof"
