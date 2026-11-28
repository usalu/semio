#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <stage-dir>...   proof overlay of the stages in T/🧰️scripts/H177/proof, every test file once on an idle worker
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; shift 2
python3 "$T/🧰️scripts/H177/make-stage-proof.py" "$T/🧰️scripts/H177/proof" "$@" > "$out.files" || exit 1
rm -f "$out"; sleep 30
for attempt in $(seq 1 40); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$out" "$budget" 1 < "$out.files" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
