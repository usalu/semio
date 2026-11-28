#!/bin/zsh
# usage (cwd = checkout): run-proof.sh <jsonl> <budget-seconds> <files-list>   runs the listed proof test files on idle workers (one at a time, or PAR at a time), retrying while no worker is idle; the reasons of local rows are kept in <jsonl>.local
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; list=$3; rm -f "$out" "$out.local"
for attempt in $(seq 1 ${ATTEMPTS:-20}); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H172/offload-proof.ts" "$out" "$budget" ${PAR:-1} < "$list" > "$out.out" 2>&1
  grep '"kind":"local"' "$out" >> "$out.local" 2>/dev/null
  sed -i '' '/"kind":"local"/d' "$out" 2>/dev/null
  python3 - "$out" "$list" <<'PY' && break
import sys,json,os
out,lst=sys.argv[1:3]
files=[l.strip() for l in open(lst,encoding="utf8") if l.strip()]
done={json.loads(l)["file"] for l in open(out,encoding="utf8") if l.strip()} if os.path.exists(out) else set()
sys.exit(0 if all(f in done for f in files) else 1)
PY
  sleep 30
done
echo finished > "$out.done"
