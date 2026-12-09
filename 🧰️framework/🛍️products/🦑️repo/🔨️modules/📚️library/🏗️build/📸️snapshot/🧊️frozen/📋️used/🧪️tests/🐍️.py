import json,os,sys,tomllib
fixture=json.load(open(sys.argv[1],encoding="utf8"))
files=fixture["files"]
def load(path): return tomllib.loads(files[path])
crates={}
for path in files:
    if path.endswith("/Cargo.toml") and "package" in load(path):
        crates[load(path)["package"]["name"]]=os.path.dirname(path)
def local(directory,section):
    table=load(directory+"/Cargo.toml")
    found=[]
    for name,spec in table.get(section,{}).items():
        if isinstance(spec,dict) and "path" in spec: found.append(os.path.normpath(os.path.join(directory,spec["path"])))
    return found
def closure(roots):
    seen=[];stack=[(d,True) for d in roots]
    while stack:
        directory,is_root=stack.pop()
        if directory in seen: continue
        seen.append(directory)
        for section in ["dependencies","build-dependencies"]+(["dev-dependencies"] if is_root else []):
            for child in local(directory,section): stack.append((child,False))
    return sorted(seen,key=lambda p:p.encode())
def manifests(directories):
    found=set()
    for directory in directories:
        found.add(directory+"/Cargo.toml")
        parent=os.path.dirname(directory)
        while parent:
            if parent+"/Cargo.toml" in files and "workspace" in load(parent+"/Cargo.toml"): found.add(parent+"/Cargo.toml")
            parent=os.path.dirname(parent)
    return found
def locks(places):
    found=set()
    for place in places:
        at=place
        while True:
            name="Cargo.lock" if at=="" else at+"/Cargo.lock"
            if name in files: found.add(name)
            if at=="": break
            at=os.path.dirname(at)
    return found
def tree(directory): return sorted(p for p in files if p.startswith(directory+"/"))
out={}
for case in fixture["cases"]:
    if case["packages"] is None: out[case["id"]]=[]; continue
    directories=closure([crates[name] for name in case["packages"]])
    used=set(manifests(directories))|locks(set(directories)|{os.path.dirname(m) for m in manifests(directories)})
    used|={".cargo/config.toml"} if ".cargo/config.toml" in files else set()
    for directory in directories: used|=set(tree(directory))
    out[case["id"]]=sorted(used,key=lambda p:p.encode())
print(json.dumps(out,ensure_ascii=False))
