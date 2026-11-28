#!/bin/zsh
# usage: retry.sh <files.txt> <out.jsonl> <rounds> ; resumable offload of proof files, repeats while a file stays unrun
cd /Users/ueli/Documents/semio || exit 1
S=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H156/offload-proof.ts"
for i in $(seq 1 $3); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$S" "$2" 1500 2 < "$1" >> "$2.log" 2>&1
  python3 - "$1" "$2" <<'P' && exit 0
import sys,json
want=[l.strip() for l in open(sys.argv[1]) if l.strip()]
done=set()
try:
    for l in open(sys.argv[2]):
        r=json.loads(l)
        if r["kind"]=="ran": done.add(r["file"])
except FileNotFoundError: pass
sys.exit(0 if all(w in done for w in want) else 1)
P
  sleep 150
done
