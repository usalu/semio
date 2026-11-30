#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <stage-dir>...   builds the H299 proof overlay and runs every proof test file on idle workers
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; shift 2
python3 "$T/🧰️scripts/H299/make-stage-proof.py" "$T/🧰️scripts/H299/proof" "$@" > "$out.files" || exit 1
rm -f "$out"; sleep 30
for attempt in 1 2 3 4 5 6; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$out" "$budget" 1 < "$out.files" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
