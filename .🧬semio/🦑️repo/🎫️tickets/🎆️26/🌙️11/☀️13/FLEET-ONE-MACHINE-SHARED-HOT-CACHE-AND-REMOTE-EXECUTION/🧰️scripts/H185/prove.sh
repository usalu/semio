#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <stage-dir>...   H155 prove.sh plus every staged `tests/<folder>/🟦️.ts` file as a test
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; shift 2
rm -rf "$T/🧰️scripts/H185/proof-$PROOF"
python3 "$T/🧰️scripts/H185/make-stage-proof.py" "$T/🧰️scripts/H185/proof-$PROOF" "$@" > "$out.files" || exit 1
python3 - "$out.files" "$T/🧰️scripts/H185/proof-$PROOF" "$@" <<'PY'
import os,sys,shutil
files=open(sys.argv[1]).read().split("\n");proof=os.path.abspath(sys.argv[2]);stages=sys.argv[3:];extra=[]
for dp,_,fs in os.walk(proof):
    for f in fs:
        p=os.path.join(dp,f)
        if f=="🟦️.ts":
            t=open(p,encoding="utf8").read()
            if 'from "bun:test"' in t[:3000]: extra.append(os.path.relpath(p,os.getcwd()))
own=os.environ["OWN_STAGE"];owntree=os.path.join(own,"tree");mine=set()
for dp,_,fs in os.walk(owntree):
    for f in fs: mine.add(os.path.relpath(os.path.join(dp,f),owntree))
import json
where0=json.load(open(os.path.join(proof,"map.json")))
extra=[os.path.relpath(where0[r],os.getcwd()) for r in mine if r in where0 and r.endswith((".test.ts","🟦️.ts")) and 'from "bun:test"' in open(os.path.join(owntree,r),encoding="utf8").read()[:3000]]
extra+=[os.path.relpath(where0[r],os.getcwd()) for r in os.environ.get("EXTRA_TESTS","").split("|") if r and r in where0]
tests=sorted(set(extra))
extras=[r for r in os.environ.get("EXTRA_TESTS","").split("|") if r and r in where0]
for r in extras:
    live=os.path.dirname(os.path.join(os.getcwd(),r));pdir=os.path.dirname(where0[r])
    for dp,_,fs in os.walk(live):
        for f in fs:
            d=os.path.join(pdir,os.path.relpath(os.path.join(dp,f),live))
            if not os.path.exists(d): os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copy(os.path.join(dp,f),d)
import json
where=where0;tops={}
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in fs:
            src=os.path.join(dp,f);rel=os.path.relpath(src,tree)
            if rel in where and (f=="🟦️.ts" and 'from "bun:test"' in open(src,encoding="utf8").read()[:3000] or rel in extras): tops[rel]=os.path.dirname(where[rel])
for r in extras: tops.setdefault(r,os.path.dirname(where0[r]))
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in fs:
            if not f.endswith((".py",".json")) or f=="stage.json": continue
            src=os.path.join(dp,f);rel=os.path.relpath(src,tree)
            for trel,pdir in tops.items():
                r=os.path.relpath(os.path.join(os.path.dirname(os.path.join(tree,rel))),os.path.dirname(os.path.join(tree,trel)))
                if r.startswith("..") and r.count("..")>2: continue
                dest=os.path.normpath(os.path.join(pdir,r,f))
                if os.path.commonpath([dest,os.path.dirname(proof)])!=os.path.dirname(proof): continue
                os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(src,dest)
for dp,_,fs in os.walk(proof):
    for f in fs:
        p=os.path.join(dp,f)
        if f=="🟦️.ts":
            t=open(p,encoding="utf8").read()
            if 'import.meta.url)' in t and '"../../../../../../../",import.meta.url' in t: open(p,"w",encoding="utf8").write(t.replace('new URL("../../../../../../../",import.meta.url)','new URL("file:///Users/ueli/Documents/semio/")'))
open(sys.argv[1],"w").write("\n".join(tests)+"\n")
PY
rm -f "$out"; sleep 30
for attempt in 1 2 3 4 5 6; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$out" "$budget" 1 < "$out.files" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
echo finished > "$out.done"
