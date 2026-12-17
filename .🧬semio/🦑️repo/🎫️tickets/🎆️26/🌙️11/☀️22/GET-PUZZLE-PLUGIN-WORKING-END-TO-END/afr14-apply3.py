#!/usr/bin/env python3
"""🔀️ Replica-rule apply of the remote state for one prefix by hand: unedited file (equals the index blob) gets the remote content, a locally edited file is three-way merged (base = index blob, same result as git merge-file), conflicts stay remote-free and are listed. Every replaced file is saved under 🗑️generated/afr14-preimages first. Usage: PREFIX OUT.json"""
import json,sys,os,glob,hashlib,urllib.parse,shutil,subprocess,tempfile
S="/mnt/semio-store/v1";WT="/home/deck/semio";P=sys.argv[1]
T=os.path.dirname(os.path.abspath(__file__));PRE=T+"/🗑️generated/afr14-preimages/"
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
idx={}
for l in subprocess.run(["git","-C",WT,"ls-files","-s","-z","--",P],capture_output=True).stdout.decode().split("\0"):
    if l:m,rest=l.split("\t",1);idx[rest]=m.split()[1]
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
def gsha(p):return subprocess.run(["git","-C",WT,"hash-object","--",p],capture_output=True).stdout.decode().strip()
out={"replaced":[],"merged":[],"conflict":[],"untracked-differs":[],"added":[]}
for p,r in sorted(R.items()):
    if r["operation"]!="put" or p in gone:continue
    fp=os.path.join(WT,p);b=f"{S}/blobs/{r['sha256'][:2]}/{r['sha256']}"
    if not os.path.exists(b):continue
    if not os.path.lexists(fp):
        os.makedirs(os.path.dirname(fp),exist_ok=True);shutil.copyfile(b,fp+".afr14.tmp");os.replace(fp+".afr14.tmp",fp);out["added"].append(p);continue
    if sha(fp)==r["sha256"]:continue
    def save():
        os.makedirs(os.path.dirname(PRE+p),exist_ok=True)
        if not os.path.exists(PRE+p):shutil.copy2(fp,PRE+p)
    ib=idx.get(p)
    if ib is None:out["untracked-differs"].append(p);continue
    if gsha(fp)==ib:
        save();shutil.copyfile(b,fp+".afr14.tmp")
        if r.get("executable"):os.chmod(fp+".afr14.tmp",0o755)
        os.replace(fp+".afr14.tmp",fp);out["replaced"].append(p);continue
    with tempfile.TemporaryDirectory() as td:
        bp=td+"/base";open(bp,"wb").write(subprocess.run(["git","-C",WT,"cat-file","blob",ib],capture_output=True).stdout)
        lp=td+"/local";shutil.copyfile(fp,lp)
        m=subprocess.run(["git","merge-file","-p",lp,bp,b],capture_output=True)
        if m.returncode==0:
            save();open(fp+".afr14.tmp","wb").write(m.stdout);os.replace(fp+".afr14.tmp",fp);out["merged"].append(p)
        else:out["conflict"].append(p)
json.dump(out,open(sys.argv[2],"w"),ensure_ascii=False)
print({k:len(v) for k,v in out.items()})
