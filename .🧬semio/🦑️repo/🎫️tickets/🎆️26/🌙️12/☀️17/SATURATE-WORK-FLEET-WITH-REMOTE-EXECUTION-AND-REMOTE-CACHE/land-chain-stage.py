"""⛓️ Builds one changeset from several stages applied in order on top of a lower stage that is about to land: each written file is taken as it is when its stage was made from the content below it, and merged three-way otherwise; deletions are carried along. The recorded base of every path is its content in the lower stage over the live tree. A conflict, a missing base copy or a write to a deleted file refuses and leaves nothing behind.
Usage, from the checkout root: python3 -I land-chain-stage.py <new-stage> <title of at most 200 characters> <lower-stage> <stage>..."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
target,title,lower,stages=sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4:]
if os.path.exists(target): sys.exit(f"{target} exists")
if len(title)>200: sys.exit(f"title has {len(title)} characters")
digest=lambda data: None if data is None else hashlib.sha256(data).hexdigest()
def read(path):
    if not os.path.isfile(path): return None
    with open(path,"rb") as handle: return handle.read()
def write(path,data):
    os.makedirs(os.path.dirname(path),exist_ok=True)
    with open(path,"wb") as handle: handle.write(data)
def files(folder):
    return sorted(os.path.relpath(os.path.join(at,name),folder) for at,_,names in os.walk(folder) for name in names if name!=".DS_Store")
def below(path):
    staged=read(os.path.join(lower,"tree",path))
    return staged if staged is not None else read(path)
current={}
def now(path):
    return current[path] if path in current else below(path)
def beside(marked):
    """Resolves conflicts of one kind only: one side kept every line of the base and added lines beside them, the other changed exactly those base lines one for one; the changed lines replace the base lines, the added ones stay. Anything else is a real conflict (None)."""
    import re
    ok=[True]
    def fix(found):
        ours,base,theirs=(found[n].split(b"\n") if found[n] is not None else [] for n in (1,2,3))
        for kept,changed in ((theirs,ours),(ours,theirs)):
            if base and len(changed)==len(base) and [l for l in kept if l in base]==base: return b"\n".join(changed[base.index(l)] if l in base else l for l in kept)+b"\n"
        ok[0]=False;return found[0]
    text=re.sub(rb"<<<<<<< [^\n]*\n(?:(.*?)\n)?\|\|\|\|\|\|\| [^\n]*\n(?:(.*?)\n)?=======\n(?:(.*?)\n)?>>>>>>> [^\n]*\n",fix,marked,flags=re.S)
    return text if ok[0] and b"<<<<<<<" not in text else None
def merge(path,base,theirs,stage):
    ours=now(path)
    if ours is None or base is None: sys.exit(f"{stage}: creates or writes what another removes or creates: {path}")
    with tempfile.TemporaryDirectory() as folder:
        names=[os.path.join(folder,name) for name in ("ours","base","theirs")]
        for name,data in zip(names,(ours,base,theirs)): write(name,data)
        run=subprocess.run(["git","merge-file","-p",*names],capture_output=True)
        if run.returncode:
            both=beside(subprocess.run(["git","merge-file","-p","--diff3",*names],capture_output=True).stdout)
            if both is None: sys.exit(f"{stage}: conflict in {path}")
            print("three-way, lines added beside a changed line",os.path.basename(stage),path);return both
    print("three-way",os.path.basename(stage),path)
    return run.stdout
for stage in stages:
    manifest=json.load(open(os.path.join(stage,"stage.json"),encoding="utf-8"))
    recorded=manifest["bases"]
    for path in files(os.path.join(stage,"tree")):
        theirs=read(os.path.join(stage,"tree",path))
        if theirs==now(path): continue
        if digest(now(path))==recorded.get(path): current[path]=theirs
        else:
            base=read(os.path.join(stage,"base",path))
            if base is None and recorded.get(path): base=read(os.path.join(stage,"base",recorded[path]))
            if digest(base)!=recorded.get(path): sys.exit(f"{stage}: no base copy for {path}")
            current[path]=merge(path,base,theirs,stage)
    for path in manifest.get("deletes",[]):
        if now(path) is None: continue
        if digest(now(path))!=recorded.get(path): sys.exit(f"{stage}: deletes a file that changed: {path}")
        current[path]=None
bases,deletes={},[]
for path,data in current.items():
    under=below(path)
    if data==under: continue
    bases[path]=digest(under)
    if under is not None: write(os.path.join(target,"base",path),under)
    if under is not None: write(os.path.join(target,"base",digest(under)),under)
    if data is None: deletes.append(path)
    else: write(os.path.join(target,"tree",path),data)
name=os.path.basename(os.path.normpath(target))
os.makedirs(os.path.join(target,"tree"),exist_ok=True)
with open(os.path.join(target,"stage.json"),"w",encoding="utf-8") as handle:
    json.dump({"version":1,"id":name,"lane":"agent","title":title,"after":[os.path.basename(os.path.normpath(lower))],"bases":bases,"deletes":sorted(deletes)},handle,ensure_ascii=False,indent=2)
print(len(files(os.path.join(target,"tree"))),"files written,",len(deletes),"deleted")
