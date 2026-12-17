#!/usr/bin/env python3
"""🧩️ Compare the sealed code closure of the running daemon with the remote state. Writes JSON to argv[1]."""
import json,sys,os,glob,hashlib,urllib.parse
S="/mnt/semio-store/v1";WT="/home/deck/semio"
base=WT+"/.cache/f/code/399a58a2549c9e5cb41986f37504ea5569327d65e3387e5c27651d3f7e3e50be/files"
paths=set()
for r,_,fs in os.walk(base):
    for f in fs:paths.add(os.path.relpath(os.path.join(r,f),base))
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={}
for k,v in d["manifest"].items():
    k=urllib.parse.unquote(k)
    if k in paths:R[k]=v
del d
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path")
        if p in paths and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
out={"sealedVsRemote":[],"workVsRemote":[],"remoteMissing":[]}
for p in sorted(paths):
    r=R.get(p)
    if not r or r["operation"]=="delete":out["remoteMissing"].append(p);continue
    if sha(os.path.join(base,p))!=r["sha256"]:out["sealedVsRemote"].append(p)
    fp=os.path.join(WT,p)
    if not os.path.exists(fp) or sha(fp)!=r["sha256"]:out["workVsRemote"].append(p)
json.dump(out,open(sys.argv[1],"w"),ensure_ascii=False)
print(len(paths),{k:len(v) for k,v in out.items()})
