#!/usr/bin/env python3
"""🧭️ Set the module files to fleet content (newest snapshot plus later journal, as afr14-compare.py computes it); every differing local file is first saved as `diff -u fleet local` under afr16-local-patches. Usage: afr16-module-sync.py plan|apply"""
import json,sys,os,glob,hashlib,urllib.parse,subprocess,shutil,difflib
S="/mnt/semio-store/v1";WT="/home/deck/semio";P="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/"
T=os.path.dirname(os.path.abspath(__file__));PAT=T+"/afr16-local-patches/";MODE=sys.argv[1]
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
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
blob=lambda r:f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
out={"snapshot":os.path.basename(snap),"differs":[],"remote-only":[],"remote-deleted":[],"local-only":[],"missing-blob":[]}
loc=set()
for r,_,fs in os.walk(os.path.join(WT,P)):
    for f in fs:loc.add(os.path.relpath(os.path.join(r,f),WT))
def patch(p,fleet,local):
    a=open(fleet,"rb").read().decode("utf-8","replace").splitlines(True) if fleet else []
    b=open(local,"rb").read().decode("utf-8","replace").splitlines(True) if local else []
    t="".join(difflib.unified_diff(a,b,"fleet/"+p,"local/"+p))
    if MODE=="apply":
        os.makedirs(os.path.dirname(PAT+p),exist_ok=True);open(PAT+p+".patch","w",encoding="utf-8").write(t)
    return len(t)
for p,r in sorted(R.items()):
    fp=os.path.join(WT,p)
    if r["operation"]=="delete":
        if p in loc:
            out["remote-deleted"].append(p)
            if MODE=="apply":
                patch(p,None,fp);os.makedirs(os.path.dirname(T+"/🗑️generated/afr16-removed/"+p),exist_ok=True);shutil.copy2(fp,T+"/🗑️generated/afr16-removed/"+p);os.remove(fp)
        continue
    if not os.path.exists(blob(r)):out["missing-blob"].append(p);continue
    if p not in loc:
        out["remote-only"].append(p)
        if MODE=="apply":
            os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(blob(r),fp+".afr16.tmp")
            if r.get("executable"):os.chmod(fp+".afr16.tmp",0o755)
            os.replace(fp+".afr16.tmp",fp)
    elif sha(fp)!=r["sha256"]:
        n=patch(p,blob(r),fp);out["differs"].append([p,n])
        if MODE=="apply":
            shutil.copyfile(blob(r),fp+".afr16.tmp")
            if r.get("executable"):os.chmod(fp+".afr16.tmp",0o755)
            os.replace(fp+".afr16.tmp",fp)
for p in sorted(loc):
    if p not in R:out["local-only"].append(p)
json.dump(out,open(T+"/🗑️generated/afr16-sync-"+MODE+".json","w"),ensure_ascii=False,indent=0)
print({k:len(v) if isinstance(v,list) else v for k,v in out.items()})
