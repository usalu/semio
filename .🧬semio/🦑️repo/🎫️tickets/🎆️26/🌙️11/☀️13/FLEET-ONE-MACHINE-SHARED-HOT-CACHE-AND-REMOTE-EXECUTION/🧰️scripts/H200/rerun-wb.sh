#!/bin/bash
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H200"; P="$T/wave-1127/proof-slots"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
slot=""
for i in $(seq 1 60); do for n in 1 2 3 4; do mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break 2; }; done; sleep 60; done
[ -z "$slot" ] && { echo noslot > "$G/wb.status"; exit 1; }
printf 'H200\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
python3 "$T/🧰️scripts/H200/make-mirror-proof.py" "$T/🧰️scripts/H200/proof" $SP/H200/stage-A $SP/H200/stage-B >/dev/null 2>&1
printf '%s\n' "$T/🧰️scripts/H200/proof/wb/🧪️tests/🟦️.ts" > "$G/files-wb.txt"; rm -f "$G/out-wb.jsonl"; sleep 75
for r in $(seq 1 10); do bun "$T/🧰️scripts/H200/offload-proof.ts" "$G/out-wb.jsonl" 300 1 < "$G/files-wb.txt" >> "$G/run-wb.log" 2>&1; grep -q '"kind":"ran"' "$G/out-wb.jsonl" 2>/dev/null && break; sleep 45; done
rm -r "$P/slot-$slot"; echo done > "$G/wb.status"
