#!/bin/zsh
# usage (cwd = checkout): slot-prove.sh <out-name> <stage-dir>   takes a proof slot (retrying every 60 s, a slot older than 30 min is stale), runs prove.sh with parallelism 1, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
W="$T/wave-1127"; out="$W/🗑️generated/H185/$1"; shift; stages=("$@")
mine=""
for round in {1..60}; do
  for n in 1 2 3 4; do
    s="$W/proof-slots/slot-$n"
    if [ -d "$s" ]; then
      ts=$(sed -n 2p "$s/owner" 2>/dev/null); now=$(date +%s)
      if [ -n "$ts" ] && [ $((now-ts)) -gt 1800 ]; then rm -r "$s"; fi
    fi
    if mkdir "$s" 2>/dev/null; then printf 'H185\n%s\n' "$(date +%s)" > "$s/owner"; mine="$s"; break; fi
  done
  [ -n "$mine" ] && break
  sleep 60
done
[ -z "$mine" ] && { echo "no slot" > "$out.done"; exit 1; }
echo "slot $mine" > "$out.slot"
zsh "$T/🧰️scripts/H155/run-proof.sh" "$out.jsonl" 1500 "$W/🗑️generated/H185/p3.jsonl.files"
rm -r "$mine"
