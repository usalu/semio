"""H219: three-way merge of a stage tree over a baseline directory (live + earlier stages). usage: merge.py <stage> <baseline-dir> <out-dir>
For every stage tree file: base = stage base/<hash> (none: new file), ours = stage file, theirs = baseline file (else live file).
Writes merged files to out-dir (only files the stage owns) and prints CONFLICT / NEW-EXISTS / MERGED / SAME lines."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
ROOT="/Users/ueli/Documents/semio/"
st,bl,out=sys.argv[1:4]
d=json.load(open(st+"/stage.json"))
def cur(rel):
    for r in (os.path.join(bl,rel),ROOT+rel):
        if os.path.exists(r): return r
    return None
res={"MERGED":0,"SAME":0,"TAKEN":0,"CONFLICT":0,"NEW":0}
for dp,_,fs in os.walk(st+"/tree"):
    for f in fs:
        p=os.path.join(dp,f);rel=os.path.relpath(p,st+"/tree");dest=os.path.join(out,rel)
        os.makedirs(os.path.dirname(dest),exist_ok=True)
        c=cur(rel)
        if rel not in d["bases"]:
            if c: print("NEW-EXISTS",rel);res["CONFLICT"]+=1
            else: res["NEW"]+=1
            shutil.copy(p,dest);continue
        base=os.path.join(st,"base",d["bases"][rel])
        if c is None: print("LIVE-GONE",rel);res["CONFLICT"]+=1;shutil.copy(p,dest);continue
        if open(c,"rb").read()==open(base,"rb").read(): shutil.copy(p,dest);res["TAKEN"]+=1;continue
        if open(c,"rb").read()==open(p,"rb").read(): shutil.copy(p,dest);res["SAME"]+=1;continue
        t=tempfile.mktemp();shutil.copy(p,t)
        r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","live",p,base,c],capture_output=True)
        open(dest,"wb").write(r.stdout)
        if r.returncode==0: res["MERGED"]+=1;print("MERGED",rel.split("library/")[-1])
        else: res["CONFLICT"]+=1;print("CONFLICT",r.returncode,"hunks",rel)
print(res)
