#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <parallel> <stage-dir>...   builds the mirror overlay of the stages and runs every proof test file on idle workers, retrying while no worker is idle
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; parallel=$3; shift 3
python3 "$T/🧰️scripts/H204/make-mirror-proof.py" "$T/🧰️scripts/H204/proof" "$@" > "$out.files" || exit 1
rm -f "$out"; sleep 90
for attempt in 1 2 3 4 5 6 7 8; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H204/offload-proof.ts" "$out" "$budget" "$parallel" < "$out.files" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
echo finished > "$out.done"
