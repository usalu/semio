#!/usr/bin/env python3
"""🔬️ List the files of the module digest closure (TSV path<TAB>sha256, relative to the module) whose content differs from fleet content (newest snapshot plus later journal). Read-only. Usage: afr16-digest-diff.py DIG.tsv"""
import json,sys,os,glob,urllib.parse
S="/mnt/semio-store/v1";WT="/home/deck/semio";M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={urllib.parse.unquote(k):v for k,v in d["manifest"].items()};del d
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        if "path" in e and e.get("hlc","")>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(e["path"],{"hlc":""})["hlc"]:R[e["path"]]=e
for l in open(sys.argv[1],encoding="utf-8"):
    rel,s=l.rstrip("\n").split("\t");p=os.path.normpath(os.path.join(M,rel));r=R.get(p)
    if r is None:print("fleet-never-held",p)
    elif r["operation"]=="delete":print("fleet-deleted",p)
    elif r["sha256"]!=s:print("differs",p,r["hlc"])
