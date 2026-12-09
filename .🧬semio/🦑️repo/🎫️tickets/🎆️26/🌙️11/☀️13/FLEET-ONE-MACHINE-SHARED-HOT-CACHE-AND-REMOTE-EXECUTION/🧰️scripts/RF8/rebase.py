"""🔁 Rebases a stage onto live: 3-way merges base/tree/live per file whose live sha256 differs from its recorded base, updates bases. usage: rebase.py STAGEDIR [--apply]"""
import sys,os,json,hashlib,subprocess,tempfile,shutil
S=sys.argv[1];apply="--apply" in sys.argv
R="/Users/ueli/Documents/semio"
sj=json.load(open(S+"/stage.json"))
def sha(p):
    return hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
out=[]
for rel,b in list(sj["bases"].items()):
    live=os.path.join(R,rel);cur=sha(live)
    if cur==b:continue
    tree=os.path.join(S,"tree",rel);base=os.path.join(S,"base",b) if b else None
    if rel in sj.get("deletes",[]) or not os.path.exists(tree):out.append(("DELETE-DRIFT",rel));continue
    if b is None:out.append(("ADD-EXISTS" if cur else "ADD-OK",rel));
    if b is None and cur is None:continue
    if b is None or not os.path.exists(base):out.append(("NOBASE",rel));continue
    t=tempfile.mkdtemp();m=os.path.join(t,"m");shutil.copyfile(tree,m)
    r=subprocess.run(["git","merge-file","-p",tree,base,live],capture_output=True)
    out.append(("MERGED" if r.returncode==0 else "CONFLICT:%d"%r.returncode,rel))
    if r.returncode==0 and apply:
        open(tree,"wb").write(r.stdout)
        shutil.copyfile(live,os.path.join(S,"base",cur));sj["bases"][rel]=cur
if apply:
    json.dump(sj,open(S+"/stage.json.tmp","w"),indent=1,ensure_ascii=False);os.replace(S+"/stage.json.tmp",S+"/stage.json")
for k,r in out:print(k,r)
print("clean" if not out else "drift")
