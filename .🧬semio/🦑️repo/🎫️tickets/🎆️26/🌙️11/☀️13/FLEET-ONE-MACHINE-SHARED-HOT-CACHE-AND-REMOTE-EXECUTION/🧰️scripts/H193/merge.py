"""H193: cumulative three-way merge of staged trees onto the live tree: usage merge.py <out-tree> <stage-dir>... ; each stage's tree file is merged against its recorded base into the running result (live content when no earlier stage touched the file); prints one line per file that needed a real merge and exits 1 on a conflict."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
ROOT="/Users/ueli/Documents/semio"
out=sys.argv[1];stages=sys.argv[2:];start=None
if stages and stages[0]=="--start": start=stages[1];stages=stages[2:]
shutil.rmtree(out,ignore_errors=True);os.makedirs(out)
cur={};bad=0;seen={}
if start:
    for d,_,fs in os.walk(start):
        for f in fs: cur[os.path.relpath(os.path.join(d,f),start)]=os.path.join(d,f)
def sha(path): return hashlib.sha256(open(path,"rb").read()).hexdigest()
for st in stages:
    j=json.load(open(st+"/stage.json"));tree=st+"/tree"
    for d,_,fs in os.walk(tree):
        for f in fs:
            mine=os.path.join(d,f);rel=os.path.relpath(mine,tree);seen[sha(mine)]=mine
            live=os.path.join(ROOT,rel)
            if os.path.exists(live): seen.setdefault(sha(live),live)
            theirs=cur.get(rel) or (live if os.path.exists(live) else None)
            b=j["bases"].get(rel)
            if b is None or theirs is None:
                cur[rel]=mine;continue
            base=st+"/base/"+b
            if hashlib.sha256(open(theirs,"rb").read()).hexdigest()==b: cur[rel]=mine;continue
            if not os.path.exists(base):
                base=seen.get(b)
                if base is None: print("NO-BASE "+rel[-80:]);bad=1;continue
            if open(theirs,"rb").read()==open(mine,"rb").read(): cur[rel]=mine;continue
            merged=os.path.join(out,rel);os.makedirs(os.path.dirname(merged),exist_ok=True)
            shutil.copy(theirs,merged+".m")
            r=subprocess.run(["git","merge-file","-p","-L","live","-L","base","-L","stage",merged+".m",base,mine],capture_output=True)
            os.remove(merged+".m")
            open(merged,"wb").write(r.stdout)
            print(("CONFLICT %d "%r.returncode if r.returncode else "merged ")+os.path.basename(st)+" "+rel[-80:])
            if r.returncode: bad=1
            cur[rel]=merged
for rel,src in cur.items():
    dst=os.path.join(out,rel)
    if os.path.abspath(src)!=os.path.abspath(dst):
        os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy(src,dst)
print(len(cur),"files")
sys.exit(bad)
