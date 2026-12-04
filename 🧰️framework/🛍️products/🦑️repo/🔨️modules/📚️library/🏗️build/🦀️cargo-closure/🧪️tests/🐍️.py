import json,sys,tomllib,os
f=json.load(sys.stdin)
root=tomllib.loads(f["root"]);shared=root.get("workspace",{}).get("dependencies",{})
def load(d):
    p=os.path.join(f["repo"],d,"Cargo.toml")
    return tomllib.load(open(p,"rb")) if os.path.exists(p) else None
def tables(m):
    ks=["dependencies","dev-dependencies","build-dependencies"]
    ts=[m.get(k) for k in ks]
    for t in m.get("target",{}).values(): ts+= [t.get(k) for k in ks]
    return [t for t in ts if t]
seen=set();missing=set();todo=[f["root_dir"]]
while todo:
    d=todo.pop()
    if d in seen: continue
    seen.add(d);m=load(d)
    if m is None: missing.add(d);continue
    for t in tables(m):
        for n,s in t.items():
            if isinstance(s,dict) and s.get("workspace") is True:
                p=shared.get(n,{}).get("path") if isinstance(shared.get(n),dict) else None
                if p: todo.append(os.path.normpath(p))
            elif isinstance(s,dict) and "path" in s: todo.append(os.path.normpath(os.path.join(d,s["path"])))
print(json.dumps({"members":sorted(seen-missing),"missing":sorted(missing)}))
