#!/usr/bin/env python3
"""➕️ aadd19 dry-run: list fleet-head puts missing locally (all prefixes). Usage: OUT.json"""
import json,sys,os,glob,urllib.parse
S="/mnt/semio-store/v1";WT="/home/deck/semio"
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={urllib.parse.unquote(k):v for k,v in d["manifest"].items()};del d
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path","")
        if p and "hlc" in e and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
miss=[p for p,r in R.items() if r["operation"]=="put" and not os.path.lexists(os.path.join(WT,p))]
json.dump({"snap":os.path.basename(snap),"total":len(R),"missing":sorted(miss)},open(sys.argv[1],"w"),ensure_ascii=False)
print(len(R),len(miss))
