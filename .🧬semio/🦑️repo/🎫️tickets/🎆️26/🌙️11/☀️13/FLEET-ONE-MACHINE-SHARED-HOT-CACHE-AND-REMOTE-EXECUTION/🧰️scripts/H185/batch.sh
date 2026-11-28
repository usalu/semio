#!/bin/zsh
# usage (cwd = checkout): batch.sh   takes one slot, proves the four sub-stages one after the other (parallelism 1), releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
W="$T/wave-1127"; G="$W/🗑️generated/H185"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
HC="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
mine=""
for round in {1..60}; do
  for n in 1 2 3 4; do
    s="$W/proof-slots/slot-$n"
    if [ -d "$s" ]; then ts=$(sed -n 2p "$s/owner" 2>/dev/null); now=$(date +%s); [ -n "$ts" ] && [ $((now-ts)) -gt 1800 ] && rm -r "$s"; fi
    if mkdir "$s" 2>/dev/null; then printf 'H185\n%s\n' "$(date +%s)" > "$s/owner"; mine="$s"; break; fi
  done
  [ -n "$mine" ] && break; sleep 60
done
[ -z "$mine" ] && { echo "no slot" > "$G/q.done"; exit 1; }
run(){ name=$1; shift; export PROOF=$name OWN_STAGE=$SP/H185/sub-$name; zsh "$T/🧰️scripts/H185/prove.sh" "$G/q-$name.jsonl" 900 "$@"; }
EXTRA_TESTS="$HC/🛡️warden/🧪️tests/🟦️.ts" run wc $SP/H185/sub-wc
EXTRA_TESTS="" run s1 $SP/H185/sub-s1
EXTRA_TESTS="" run s2 $SP/H185/sub-s2
EXTRA_TESTS="" run c $SP/H185/sub-c
rm -r "$mine"; echo done > "$G/q.done"
