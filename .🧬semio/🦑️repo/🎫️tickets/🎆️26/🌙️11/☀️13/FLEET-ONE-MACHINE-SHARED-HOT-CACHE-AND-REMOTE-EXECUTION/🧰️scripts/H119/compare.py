#!/usr/bin/env python3
"""compare.py <generated-dir>: classify every file of the preload census against the suite-runner baseline (fb-*.json) and the local no-preload rows (base.jsonl)."""
import json,glob,os,sys
g=sys.argv[1]
pre={}
for l in open(g+"/pre.jsonl"):
    r=json.loads(l); pre[r['file']]=r
base={}
for f in sorted(glob.glob(g+"/fb-??.json")):
    try: d=json.load(open(f))
    except Exception: continue
    for r in d.get("files",[]): base[r["file"]]=r
for l in open(g+"/base.jsonl"):
    r=json.loads(l); base.setdefault(r["file"],{"status":"failed" if r["exit"] else "passed","pass":r["pass"],"fail":r["fail"],"local":True})
out={"a":[],"b":[],"c":[],"ok":[],"nobase":[]}
for f,r in pre.items():
    un=len(r["unobserved"]); fails=(r["fail"] or 0)
    bad=bool(r["exit"]) or r["status"]!="ran"
    if un: out["a"].append((f,un))
    if not bad: out["ok"].append(f); continue
    b=base.get(f)
    if b is None: out["nobase"].append(f); continue
    bfail=b.get("fail") or 0
    if b.get("status")=="failed" and fails-un<=max(bfail,1 if bfail==0 else 0): out["b"].append(f)
    elif b.get("status")=="passed" and fails-un>0: out["c"].append((f,fails-un,r["failed"][:3]))
    elif b.get("status") in("skipped",): out["b"].append(f)
    else: out["b"].append(f)
json.dump(out,open(g+"/classes.json","w"),ensure_ascii=False,indent=1)
print({k:len(v) for k,v in out.items()})
