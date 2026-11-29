"""H236: restages a stage onto live (optionally onto live plus earlier stages that are not landed yet): every staged file whose base differs from the current version is three-way merged (base from a landed rollback point or an earlier stage tree); the conflict of the command file is resolved by resolve-command.py. usage: rebase.py <stage> <out-stage> [--virtual <stage>...] [--also <original earlier stage>...] [--resolve <h92|stage-2>]; prints what it did, writes nothing live."""
import glob,hashlib,json,os,shutil,subprocess,sys
R="/Users/ueli/Documents/semio";HERE=os.path.dirname(os.path.abspath(__file__))
a=sys.argv[1:];stage,out=a[0],a[1];virtual=[];resolve=None;also=[]
if "--also" in a:
    i=a.index("--also");j=next((k for k in range(i+1,len(a)) if a[k].startswith("--")),len(a));also=a[i+1:j];a=a[:i]+a[j:]
if "--resolve" in a:resolve=a[a.index("--resolve")+1];a=a[:a.index("--resolve")]+a[a.index("--resolve")+2:]
if "--virtual" in a:virtual=a[a.index("--virtual")+1:]
sha=lambda b:hashlib.sha256(b).hexdigest()
rd=lambda p:open(p,"rb").read() if os.path.isfile(p) else None
def current(p):
    for v in reversed(virtual):
        b=rd(v+"/tree/"+p)
        if b is not None:return b
    return rd(R+"/"+p)
befores=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/land/*/rollback/*/before")))
def find(path,h):
    cands=[R+"/"+path]+[d+"/"+path for d in befores]+[e+"/tree/"+path for e in virtual+also]+[stage+"/base/"+h]
    for c in cands:
        b=rd(c)
        if b is not None and sha(b)==h:return b
    return None
shutil.rmtree(out,ignore_errors=True);shutil.copytree(stage,out)
d=json.load(open(out+"/stage.json",encoding="utf8"));bad=[];merged=[];same=[];solved=[]
for p,h in list(d["bases"].items()):
    live=current(p);lh=sha(live) if live is not None else None
    if lh==h:continue
    t=out+"/tree/"+p
    if h is None or not os.path.isfile(t):
        d["bases"][p]=lh;same.append(p);continue
    base=find(p,h)
    if base is None:bad.append((p,"no-base"));continue
    mine=rd(t)
    if mine==base:
        open(t,"wb").write(live);d["bases"][p]=lh;same.append(p);continue
    if live is None:bad.append((p,"live-gone"));continue
    tmp=out+"/.m";os.makedirs(tmp,exist_ok=True)
    open(tmp+"/b","wb").write(base);open(tmp+"/l","wb").write(live);open(tmp+"/m","wb").write(mine)
    r=subprocess.run(["git","merge-file","-p","-L","staged","-L","base","-L","live",tmp+"/m",tmp+"/b",tmp+"/l"],capture_output=True)
    if r.returncode>0:
        if resolve and p.endswith("🔬️test-file/⌨️command/🟦️.ts"):
            open(tmp+"/live","wb").write(rd(R+"/"+p))
            subprocess.run(["python3",HERE+"/resolve-command.py",tmp+"/live",t,resolve],check=True);d["bases"][p]=lh;solved.append(p);continue
        if p.endswith("🚉️land/🔬️gates/🟦️.ts"):
            u=subprocess.run(["git","merge-file","-p","--union",tmp+"/m",tmp+"/b",tmp+"/l"],capture_output=True)
            open(t,"wb").write(u.stdout);d["bases"][p]=lh;solved.append(p);continue
        bad.append((p,"conflict %d"%r.returncode));continue
    open(t,"wb").write(r.stdout);d["bases"][p]=lh;merged.append(p)
shutil.rmtree(out+"/.m",ignore_errors=True)
json.dump(d,open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
tail=lambda p:p.split("build/")[-1]
print("merged",[tail(p) for p in merged]);print("resolved",[tail(p) for p in solved]);print("taken-live",[tail(p) for p in same]);print("PROBLEMS",[(tail(p),w) for p,w in bad])
