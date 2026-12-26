"""🧱️ Builds the changeset that sits on top of another stage: every file of the given stages three-way merged, against the base its own stage was made from, onto the lower stage's content where it writes the file and the live file otherwise; the recorded base is that content. Conflicts are written with markers into <new-stage>/conflicts and listed, the stage then has no tree entry for them.
Usage, from the checkout root: python3 -I land-stack-stage.py <new-stage> <lower-stage> <stage>..."""
import hashlib,json,os,subprocess,sys,tempfile
target,lower,stages=sys.argv[1],sys.argv[2],sys.argv[3:]
if os.path.exists(target): sys.exit(f"{target} exists")
digest=lambda data: None if data is None else hashlib.sha256(data).hexdigest()
def read(path):
    if not os.path.exists(path): return None
    with open(path,"rb") as handle: return handle.read()
def write(path,data):
    os.makedirs(os.path.dirname(path),exist_ok=True)
    with open(path,"wb") as handle: handle.write(data)
under,merged,conflicts={},{},[]
for stage in stages:
    manifest=json.load(open(os.path.join(stage,"stage.json"),encoding="utf-8"))
    if manifest.get("deletes"): sys.exit(f"{stage}: deletions are not stacked")
    tree=os.path.join(stage,"tree")
    for path in sorted(os.path.relpath(os.path.join(folder,name),tree) for folder,_,names in os.walk(tree) for name in names if name!=".DS_Store"):
        recorded=manifest["bases"].get(path)
        base=None if recorded is None else read(os.path.join(stage,"base",path))
        if recorded is not None and digest(base)!=recorded: sys.exit(f"{stage}: no base copy for {path}")
        if path not in merged:
            held=read(os.path.join(lower,"tree",path))
            under[path]=merged[path]=held if held is not None else read(path)
        current,theirs=merged[path],read(os.path.join(tree,path))
        if current==base: merged[path]=theirs
        elif theirs not in (base,current):
            if None in (current,base): sys.exit(f"one side creates what another creates: {path}")
            with tempfile.TemporaryDirectory() as folder:
                names=[os.path.join(folder,name) for name in ("lower","base","theirs")]
                for name,data in zip(names,(current,base,theirs)): write(name,data)
                run=subprocess.run(["git","merge-file","-p","--diff3","-L","lower","-L","base","-L",os.path.basename(stage),*names],capture_output=True)
            print("three-way",os.path.basename(stage),path,"conflicts",run.returncode)
            if run.returncode:
                write(os.path.join(target,"conflicts",path),run.stdout)
                conflicts.append(path)
            merged[path]=run.stdout
bases={}
for path,data in merged.items():
    if data==under[path] or path in conflicts: continue
    bases[path]=digest(under[path])
    if under[path] is not None: write(os.path.join(target,"base",path),under[path])
    write(os.path.join(target,"tree",path),data)
name=os.path.basename(os.path.normpath(target))
os.makedirs(os.path.join(target,"tree"),exist_ok=True)
json.dump({"version":1,"id":name,"lane":"agent","title":name,"after":[os.path.basename(os.path.normpath(lower))],"bases":bases,"deletes":[]},open(os.path.join(target,"stage.json"),"w",encoding="utf-8"),ensure_ascii=False,indent=2)
print(len(bases),"files;",len(conflicts),"conflicts",conflicts)
