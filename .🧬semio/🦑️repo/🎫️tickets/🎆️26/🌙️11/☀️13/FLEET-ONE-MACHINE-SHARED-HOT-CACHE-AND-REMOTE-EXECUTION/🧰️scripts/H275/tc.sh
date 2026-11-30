#!/bin/zsh
# usage (cwd = checkout): tc.sh <out-prefix>: takes a proof slot, builds the synthetic stage of the merged tree, runs H192's guarded typecheck window (budget-table mutex, table restored and checked), releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
out=$1; slot=""
for i in $(seq 1 90); do
  for n in 1 2 3 4; do
    mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }
    age=$(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || echo 0) ))
    [ $age -gt 1800 ] && rm -r "$P/slot-$n" 2>/dev/null && mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 1; }
printf 'H275\n%s\n' $(date +%s) > "$P/slot-$slot/owner"
python3 -I "$T/🧰️scripts/H275/make-tcstage.py"
mkdir -p "$SP/H275"; mkdir -p "$T/wave-1127/🗑️generated/H192"
zsh "$T/🧰️scripts/H192/typecheck-guarded.sh" "$out" "$SP/H275/tcstage" > "$out.guard" 2>&1
echo "exit $?" > "$out.status"
rm -r "$P/slot-$slot"
