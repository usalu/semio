#!/usr/bin/env python3
"""♻️ Write the remote content of a subtree into the worktree (what the retired daemon cannot apply). A file edited locally since 2026-12-08 that differs is skipped and listed. Usage: PREFIX OUT.json"""
import json,sys,os,glob,hashlib,urllib.parse,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio";P=sys.argv[1];SINCE=1796680800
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
    fp=os.path.join(WT,p)
    if r["operation"]!="put":
        continue
    if os.path.exists(fp):
        if sha(fp)==r["sha256"]:continue
        if os.path.getmtime(fp)>=SINCE:skip.append((p,"local-edit"));continue
    b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b) or sha(b)!=r["sha256"]:skip.append((p,"blob"));continue
    tmp=fp+".afr14.tmp";os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(b,tmp)
    if r.get("executable"):os.chmod(tmp,0o755)
    os.replace(tmp,fp);done.append(p)
json.dump({"done":done,"skipped":skip},open(sys.argv[2],"w"),ensure_ascii=False)
print(len(done),len(skip),skip[:10])
