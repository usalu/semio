#!/bin/zsh
# usage: retry.sh <list> <out.jsonl> <rounds>
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
for i in $(seq 1 $3); do
  zsh "$G/🧰️scripts/H154/run-census.sh" "$1" "$2" 900 3
  python3 - "$1" "$2" <<'P' && exit 0
import json,sys
want=[l.strip() for l in open(sys.argv[1]) if l.strip()]
ran={json.loads(l)["file"] for l in open(sys.argv[2]) if json.loads(l)["kind"]=="ran"}
sys.exit(0 if all(w in ran for w in want) else 1)
P
  sleep 60
done
