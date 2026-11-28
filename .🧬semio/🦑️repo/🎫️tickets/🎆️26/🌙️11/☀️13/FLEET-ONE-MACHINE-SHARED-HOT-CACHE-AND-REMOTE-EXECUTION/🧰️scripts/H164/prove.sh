#!/bin/zsh
# usage: prove.sh <out-name> <parallel> <stage...>   builds the proof overlay, waits for the replica, runs on idle workers
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G="$T/wave-1127/🗑️generated/H164"
out=$1; par=$2; shift 2
python3 "$T/🧰️scripts/H164/make-proof.py" "$@" > "$G/$out.files" || exit 1
sleep 20
rm -f "$G/$out.jsonl"
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H164/offload-proof.ts" "$G/$out.jsonl" 900 $par < "$G/$out.files"
python3 - "$G/$out.jsonl" <<'P'
import json,sys
for l in open(sys.argv[1]):
    r=json.loads(l);print(r["file"][-22:],r["kind"],r.get("status"),r.get("pass"),r.get("fail"),r.get("origin"),r.get("detail"))
    if r.get("fail") or r["kind"]!="ran":print((r.get("tail") or "")[-3000:])
P
