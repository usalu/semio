#!/bin/zsh
# usage: prove.sh <out.jsonl> <stages...>  (rebuilds proof overlay for the stages, runs on idle workers, prints result)
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H158"
out=$1; shift
python3 $D/make-proof.py "$@" > $out.list; sleep 4
for i in 1 2 3 4 5; do rm -f $out; BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun $D/offload-proof.ts $out 1500 3 < $out.list >/dev/null; grep -q '"kind":"local"' $out || break; sleep 40; done
python3 - $out <<'PY'
import json,re,sys
for l in open(sys.argv[1]):
    r=json.loads(l); print(r["file"].split("proof/")[-1][:10],r.get("kind"),r.get("status"),r.get("pass"),r.get("fail"),r.get("reason"))
    for m in re.finditer(r"(?m)^(error: .*|\(fail\) .*)$",r.get("tail","")): print("  ",m.group(0)[:260])
PY
