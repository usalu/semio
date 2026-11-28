#!/bin/zsh
# usage: prove-loop.sh <out-name> <parallel> <rounds> <stage...>  one overlay, retried until every file ran on a worker
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G="$T/wave-1127/🗑️generated/H164"
out=$1; par=$2; rounds=$3; shift 3
python3 "$T/🧰️scripts/H164/make-proof.py" "$@" > "$G/$out.files" || exit 1
sleep 25
rm -f "$G/$out.jsonl"
for i in $(seq 1 $rounds); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H164/offload-proof.ts" "$G/$out.jsonl" 900 $par < "$G/$out.files" > "$G/$out.round.log" 2>&1
  left=$(python3 - "$G/$out.jsonl" "$G/$out.files" <<'P'
import json,sys,os
done={json.loads(l)["file"] for l in open(sys.argv[1]) if l.strip() and json.loads(l)["kind"]=="ran"} if os.path.exists(sys.argv[1]) else set()
print(len([f for f in open(sys.argv[2]).read().split("\n") if f and f not in done]))
P
)
  [ "$left" = "0" ] && break
  sleep 45
done
echo finished > "$G/$out.done"
