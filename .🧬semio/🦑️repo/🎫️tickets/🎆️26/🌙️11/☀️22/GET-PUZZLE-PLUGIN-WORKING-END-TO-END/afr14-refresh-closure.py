#!/usr/bin/env python3
"""♻️ Write the remote content of the stale code closure into the worktree (what the retired daemon cannot apply). Only a file that still equals the sealed copy is replaced; a file with a newer local edit is skipped and listed. Needs afr14-closure-diff.py output."""
import json,sys,os,glob,hashlib,urllib.parse,shutil
S="/mnt/semio-store/v1";WT="/home/deck/semio"
base=WT+"/.cache/f/code/399a58a2549c9e5cb41986f37504ea5569327d65e3387e5c27651d3f7e3e50be/files"
todo=set(json.load(open(sys.argv[1]))["sealedVsRemote"])
snap=sorted(glob.glob(S+"/snapshots/*/*.json"),key=os.path.basename)[-1]
d=json.load(open(snap));h0=d["hlc"];R={}
for k,v in d["manifest"].items():
    k=urllib.parse.unquote(k)
    if k in todo:R[k]=v
del d
for seg in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)<int(h0.split("-")[0])/1000-60:continue
    for l in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path")
        if p in todo and e["hlc"]>h0 and e.get("operation") in("put","delete") and e["hlc"]>R.get(p,{"hlc":""})["hlc"]:R[p]=e
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
done=[];skip=[]
for p in sorted(todo):
    r=R.get(p);fp=os.path.join(WT,p)
    if not r or r["operation"]!="put":skip.append((p,"no-put"));continue
    if os.path.exists(fp) and sha(fp)!=sha(os.path.join(base,p)):skip.append((p,"local-edit"));continue
    b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b) or sha(b)!=r["sha256"]:skip.append((p,"blob"));continue
    tmp=fp+".afr14.tmp";os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(b,tmp)
    if r.get("executable"):os.chmod(tmp,0o755)
    os.replace(tmp,fp);done.append(p)
json.dump({"done":done,"skipped":skip},open(sys.argv[2],"w"),ensure_ascii=False)
print(len(done),skip[:20])
