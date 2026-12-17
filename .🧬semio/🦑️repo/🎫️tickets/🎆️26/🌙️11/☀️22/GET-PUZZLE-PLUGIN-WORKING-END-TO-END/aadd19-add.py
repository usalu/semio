#!/usr/bin/env python3
"""➕️ aadd19 pure-add pass over the whole tree (never overwrites; skips .git, locally deleted paths per afr14-compare). Usage: DRY.json OUT.json"""
import json,sys,os,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio"
T=os.path.dirname(os.path.abspath(__file__))
gone=set(json.load(open(T+"/🗑️generated/afr14-compare-syncable.json"))["local-deleted"])
miss=[p for p in json.load(open(sys.argv[1]))["missing"] if not p.startswith(".git/")]
# re-resolve head entries
import glob,urllib.parse
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={urllib.parse.unquote(k):v for k,v in d["manifest"].items()};del d
want=set(miss)
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path","")
        if p in want and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
done=[];skip=[]
for p in miss:
    if p.startswith(".git/"):continue
    if p in gone:skip.append((p,"locally-deleted"));continue
    r=R[p]
    if r["operation"]!="put":skip.append((p,"fleet-deleted"));continue
    fp=os.path.join(WT,p)
    if os.path.lexists(fp):skip.append((p,"exists"));continue
    b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b):skip.append((p,"blob"));continue
    tmp=fp+".aadd19.tmp";os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(b,tmp)
    if r.get("executable"):os.chmod(tmp,0o755)
    os.link(tmp,fp) if False else os.replace(tmp,fp);done.append(p)
json.dump({"done":done,"skipped":skip},open(sys.argv[2],"w"),ensure_ascii=False)
print(len(done),len(skip))
