#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
W="$T/wave-1127"; H="$T/🧰️scripts/H179"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H179
out=$SP/proof-run.jsonl; rm -f $out $out.out
python3 "$H/make-proof.py" "$H/proof" $SP/stage-A $SP/snapshot.json > $out.files || exit 1
slot=""
for i in $(seq 1 180); do
  now=$(date +%s)
  for n in 1 2 3 4; do
    d="$W/proof-slots/slot-$n"
    if mkdir "$d" 2>/dev/null; then slot=$d; break; fi
    o=$(sed -n 2p "$d/owner" 2>/dev/null)
    if [ -n "$o" ] && [ $((now-o)) -gt 1800 ]; then rm -r "$d"; if mkdir "$d" 2>/dev/null; then slot=$d; break; fi; fi
  done
  [ -n "$slot" ] && break
  sleep 60
done
[ -z "$slot" ] && { echo noslot > $out.out; exit 1; }
printf 'H179\n%s\n' "$(date +%s)" > "$slot/owner"
sleep 35
for attempt in 1 2 3 4 5 6 7 8; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$H/offload-proof.ts" $out 1200 2 < $out.files > $out.out 2>&1
  grep -q 'budgets are invalid' $out && { rm -f $out; sleep 60; continue; }
  grep -q "real.test.ts.*\"kind\":\"ran\"" $out && break
  sed -i '' '/"kind":"local"/d' $out; sleep 60
done
rm -r "$slot"
echo finished >> $out.out
