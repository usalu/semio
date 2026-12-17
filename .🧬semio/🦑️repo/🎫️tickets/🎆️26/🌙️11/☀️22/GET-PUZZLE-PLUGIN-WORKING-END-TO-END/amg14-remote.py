#!/usr/bin/env python3
"""🔎 Read-only: extract the newest fleet (store) content of every worktree path under a prefix into the scratchpad r/ tree, and list paths whose live content differs. Usage: PREFIX"""
import json,os,sys,glob,urllib.parse,hashlib,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio";P=sys.argv[1]
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/r/"
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={}
for k,v in d["manifest"].items():
    k=urllib.parse.unquote(k)
    if k.startswith(P):R[k]=v
del d
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path","")
        if p.startswith(P) and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
for p,r in sorted(R.items()):
    if r["operation"]!="put":continue
    b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b):continue
    fp=os.path.join(WT,p)
    if not os.path.exists(fp) or hashlib.sha256(open(fp,"rb").read()).hexdigest()!=r["sha256"]:
        os.makedirs(os.path.dirname(O+p),exist_ok=True);shutil.copyfile(b,O+p);print(p)
