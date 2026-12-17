#!/usr/bin/env python3
"""➕️ Add remote files that are missing locally under a prefix (never overwrites, never resurrects a path that was deleted locally per afr14-compare). Usage: PREFIX OUT.json [UPDATE_PREFIX]; files under UPDATE_PREFIX are also updated when they equal no local edit (mtime before 2026-12-08)."""
import json,sys,os,glob,hashlib,urllib.parse,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio";P=sys.argv[1];U=sys.argv[3] if len(sys.argv)>3 else None
T=os.path.dirname(os.path.abspath(__file__))
gone=set(json.load(open(T+"/🗑️generated/afr14-compare-syncable.json"))["local-deleted"])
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
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
done=[];skip=[]
for p,r in sorted(R.items()):
    if r["operation"]!="put" or p in gone:continue
    fp=os.path.join(WT,p)
    if os.path.lexists(fp):
        if not(U and p.startswith(U)) or sha(fp)==r["sha256"]:continue
        if os.path.getmtime(fp)>=1796680800:skip.append((p,"local-edit"));continue
    b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b):skip.append((p,"blob"));continue
    tmp=fp+".afr14.tmp";os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(b,tmp)
    if r.get("executable"):os.chmod(tmp,0o755)
    os.replace(tmp,fp);done.append(p)
json.dump({"done":done,"skipped":skip},open(sys.argv[2],"w"),ensure_ascii=False)
print(len(done),len(skip))
