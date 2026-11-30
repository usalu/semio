"""H219: assemble a landing stage from a merged tree. usage: assemble.py <merged> <stage-dir> <id> <title> <after,...|-> <baseline-dir>...
A merged file equal to its baseline (first baseline dir holding it, else the live file) is not stage-owned, and neither is one that the live file already holds byte for byte; base bytes go to base/<sha256>."""
import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio/"
merged,stage,sid,title,after=sys.argv[1:6];bls=sys.argv[6:]
assert len(title)<=200,len(title)
sha=lambda b:hashlib.sha256(b).hexdigest()
shutil.rmtree(stage,ignore_errors=True);os.makedirs(stage+"/tree");os.makedirs(stage+"/base")
bases={};new=[];n=0
for d,_,fs in os.walk(merged):
    for f in fs:
        p=os.path.join(d,f);rel=os.path.relpath(p,merged);data=open(p,"rb").read()
        base=None
        for c in [os.path.join(b,rel) for b in bls]+[ROOT+rel]:
            if os.path.exists(c): base=open(c,"rb").read();break
        if base==data: continue
        if os.path.exists(ROOT+rel) and open(ROOT+rel,"rb").read()==data: continue
        dest=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(p,dest);n+=1
        if base is None: new.append(rel)
        else: h=sha(base);bases[rel]=h;open(os.path.join(stage,"base",h),"wb").write(base)
j={"version":1,"id":sid,"lane":"H219","title":title,"bases":dict(sorted(bases.items())),"deletes":[]}
if after!="-": j["after"]=after.split(",")
json.dump(j,open(stage+"/stage.json","w"),ensure_ascii=False,indent=1)
print(sid,n,"files",len(bases),"based",len(new),"new")
