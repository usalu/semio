#!/usr/bin/env python3
"""🧩️ Materialize base/local/remote and a diff3 file per conflicting path under the scratchpad for a manual merge. Read-only for the worktree."""
import json,os,sys,glob,urllib.parse,subprocess,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio";T=os.path.dirname(os.path.abspath(__file__))
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/m/"
PRE=T+"/🗑️generated/afr14-preimages/"
r1=json.load(open(T+"/🗑️generated/afr14-restore1.json"))["conflict"]
a3=json.load(open(T+"/🗑️generated/afr14-apply3.json"))["conflict"]
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={}
want=set(a3)
for k,v in d["manifest"].items():
    k=urllib.parse.unquote(k)
    if k in want:R[k]=v
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path","")
        if p in want and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
items=[(p,"r1") for p in r1]+[(p,"a3") for p in a3]
idx=[]
for i,(p,k) in enumerate(items):
    n=f"{i:03d}";dd=O+n;os.makedirs(dd,exist_ok=True)
    ib=subprocess.run(["git","-C",WT,"ls-files","-s","--",p],capture_output=True).stdout.decode().split()
    open(dd+"/base","wb").write(subprocess.run(["git","-C",WT,"cat-file","blob",ib[1]],capture_output=True).stdout if ib else b"")
    if k=="r1":
        shutil.copyfile(PRE+p,dd+"/local");shutil.copyfile(os.path.join(WT,p),dd+"/remote")
    else:
        shutil.copyfile(os.path.join(WT,p),dd+"/local")
        r=R.get(p)
        if r and r.get("operation")=="put":shutil.copyfile(f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}",dd+"/remote")
        else:open(dd+"/remote","wb").write(b"")
    m=subprocess.run(["git","merge-file","-p","--diff3","-L","local","-L","base","-L","remote",dd+"/local",dd+"/base",dd+"/remote"],capture_output=True).stdout
    open(dd+"/diff3","wb").write(m)
    nc=m.count(b"\n<<<<<<< ")+(1 if m.startswith(b"<<<<<<< ") else 0)
    idx.append((n,k,p,nc,len(m)))
json.dump(idx,open(O+"index.json","w"),ensure_ascii=False)
for x in idx:print(x[0],x[1],x[3],x[4],x[2].split("🧰️framework/")[1][-90:])
