#!/usr/bin/env python3
"""🧩️ Compare one local subtree with the remote state (snapshot plus later events). Usage: afr14-module-diff.py PREFIX"""
import json,sys,os,glob,hashlib,urllib.parse
S="/mnt/semio-store/v1";P=sys.argv[1];WT="/home/deck/semio"
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={}
for k,v in d["manifest"].items():
    k=urllib.parse.unquote(k)
    if k.startswith(P):R[k]=v
del d
ev=[]
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        if e.get("path","").startswith(P) and e["hlc"]>h0 and e.get("operation") in("put","delete"):ev.append(e)
for e in sorted(ev,key=lambda e:e["hlc"]):R[e["path"]]=e
def sha(p):return hashlib.sha256(open(p,"rb").read()).hexdigest()
loc={}
for r,_,fs in os.walk(os.path.join(WT,P)):
    for f in fs:
        fp=os.path.join(r,f);loc[os.path.relpath(fp,WT)]=fp
for p,v in sorted(R.items()):
    if v["operation"]=="delete":
        if p in loc:print("remote-deleted-local-exists",p)
    elif p not in loc:print("remote-only",p)
    elif sha(loc[p])!=v["sha256"]:print("differs",p,v["hlc"])
for p in loc:
    if p not in R:print("local-only",p)
