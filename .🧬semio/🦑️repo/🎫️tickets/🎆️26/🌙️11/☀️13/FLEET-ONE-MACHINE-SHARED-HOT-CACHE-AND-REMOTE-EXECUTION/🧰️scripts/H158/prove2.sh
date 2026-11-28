#!/bin/zsh
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H158"
out=$1; shift
python3 $D/make-proof.py "$@" > $out.list; echo "$D/proof-identity/🟦️.ts" >> $out.list; sleep 4
for i in 1 2 3 4 5 6 7 8; do BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun $D/offload-proof.ts $out 1500 3 < $out.list >/dev/null; python3 - $out $out.list <<'P'
import json,sys
done={json.loads(l)["file"] for l in open(sys.argv[1]) if json.loads(l)["kind"]=="ran"} if __import__("os").path.exists(sys.argv[1]) else set()
todo=[l.strip() for l in open(sys.argv[2]) if l.strip() and l.strip() not in done]
sys.exit(1 if todo else 0)
P
[ $? -eq 0 ] && break; sleep 60; done
python3 $D/summ.py $out 6 > $out.txt
