#!/bin/zsh
# H166: retry an offload-proof list until every file ran on a worker (never locally). usage: retry.sh <list> <jsonl> <rounds>
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
for i in $(seq 1 $3); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H166/offload-proof.ts" "$2" 600 2 < "$1" >> "$2.log" 2>&1
  python3 - "$1" "$2" <<'EOF' && exit 0
import json,sys
want=[l.strip() for l in open(sys.argv[1],encoding="utf8") if l.strip()]
ran={json.loads(l)["file"] for l in open(sys.argv[2],encoding="utf8") if json.loads(l)["kind"]=="ran"}
sys.exit(0 if all(w in ran for w in want) else 1)
EOF
  sleep 45
done
