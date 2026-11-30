"""H272: restages an ordered chain of stages on current live by true three-way merges. usage: chain-merge.py <out-stage> <id> <title> <stage>... ; base of each file = content whose sha equals the stage base (earlier stage tree, git history, or none)."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
R="/Users/ueli/Documents/semio";out,sid,title=sys.argv[1:4];stages=sys.argv[4:]
sha=lambda b:hashlib.sha256(b).hexdigest()
def rd(p):
    return open(p,"rb").read() if os.path.isfile(p) else None
cur={};baseof={};trees=[];conf=[];notes=[]
RB="/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/rollback"
idx={}
for dp,_,fs in os.walk(RB):
    for f in fs:
        if f=="rollback.json":continue
        p=os.path.join(dp,f)
        if "/before/" in p:idx.setdefault(sha(open(p,"rb").read()),p)
SPR="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
for sub in ("H228","H212","H205","H203","H199","H191","H131","H92","H229","H232","H227"):
    for dp,_,fs in os.walk(SPR+"/"+sub):
        if "node_modules" in dp:continue
        for f in fs:
            p=os.path.join(dp,f)
            try:
                if os.path.getsize(p)<4000000:idx.setdefault(sha(open(p,"rb").read()),p)
            except OSError:pass
def history(rel,h):
    if h in idx:return open(idx[h],"rb").read()
    r=subprocess.run(["git","-C",R,"log","--format=%H","-n","60","--",rel],capture_output=True,text=True).stdout.split()
    for c in r:
        b=subprocess.run(["git","-C",R,"show",c+":"+rel],capture_output=True).stdout
        if sha(b)==h:return b
    return None
for s in stages:
    d=json.load(open(s+"/stage.json",encoding="utf8"))
    files=[]
    for dp,_,fs in os.walk(s+"/tree"):
        for f in fs:files.append(os.path.relpath(os.path.join(dp,f),s+"/tree"))
    for rel in sorted(files):
        theirs=rd(s+"/tree/"+rel);bh=d["bases"].get(rel)
        live=rd(R+"/"+rel)
        ours=cur.get(rel,live)
        if bh is None:
            if rel in cur or live is not None:
                if (cur.get(rel) or live)==theirs:continue
                conf.append((rel,"new-exists"));continue
            cur[rel]=theirs;continue
        base=None
        for t in reversed(trees):
            b=rd(t+"/tree/"+rel)
            if b is not None and sha(b)==bh:base=b;break
        if base is None and live is not None and sha(live)==bh:base=live
        if base is None:base=history(rel,bh)
        if base is None:conf.append((rel,"base-not-found"));continue
        if ours==theirs:cur[rel]=ours;continue
        if sha(ours)==bh:cur[rel]=theirs;continue
        if base==theirs:cur[rel]=ours;continue
        with tempfile.TemporaryDirectory() as td:
            for n,b in(("o",ours),("b",base),("t",theirs)):open(td+"/"+n,"wb").write(b)
            r=subprocess.run(["git","merge-file","-p",td+"/o",td+"/b",td+"/t"],capture_output=True)
        if r.returncode>0:conf.append((rel,"conflict %d"%r.returncode))
        cur[rel]=r.stdout
    for rel in d.get("deletes",[]):notes.append(("delete",rel))
    trees.append(s)
shutil.rmtree(out,ignore_errors=True)
bases={}
for rel,b in cur.items():
    live=rd(R+"/"+rel)
    if live is not None and live==b:continue
    p=out+"/tree/"+rel;os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"wb").write(b)
    bases[rel]=sha(live) if live is not None else None
dels=sorted({r for k,r in notes if k=="delete"})
json.dump({"version":1,"id":sid,"lane":"H272","title":title,"bases":bases,"deletes":dels},open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print("files",len(bases),"deletes",len(dels));
for c in conf:print("PROBLEM",c[1],c[0])
