#!/bin/zsh
# usage: retry.sh <input-list> <out.jsonl> <rounds>
cd /Users/ueli/Documents/semio || exit 1
P=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H152"
for i in $(seq 1 $3); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$P/offload-proof.ts" "$2" 1700 3 < "$1"
  left=$(python3 - "$1" "$2" <<'P'
import json,sys,os
done={json.loads(l)["file"] for l in open(sys.argv[2]) if l.strip() and json.loads(l)["kind"]=="ran"} if os.path.exists(sys.argv[2]) else set()
print(len([l for l in open(sys.argv[1]).read().split("\n") if l.strip() and l.strip() not in done]))
P
)
  [ "$left" = "0" ] && break
  sleep 45
done
