import json,sys
def table(t):return t if isinstance(t,dict) else {}
def deps(t,kinds):
    out={}
    for kind in kinds:
        red={}
        for alias,d in table(t.get(kind)).items():
            if not isinstance(d,dict):continue
            if d.get("workspace") is True:red[alias]={"workspace":True}
            elif d.get("path"):
                e={"path":d["path"]}
                if "package" in d:e["package"]=d["package"]
                red[alias]=e
        if red:out[kind]=red
    return out
def graph(m,tests):
    kinds=["dependencies","build-dependencies"]+(["dev-dependencies"] if tests else [])
    out=dict(deps(m,kinds))
    p=m.get("package")
    if isinstance(p,dict) and "workspace" in p:out["package"]={"workspace":p["workspace"]}
    tg={}
    for name,owner in table(m.get("target")).items():
        r=deps(owner,kinds) if isinstance(owner,dict) else {}
        if r:tg[name]=r
    if tg:out["target"]=tg
    w=m.get("workspace")
    if w:
        out["workspace"]={"dependencies":{a:({"path":d["path"],**({"package":d["package"]} if "package" in d else {})}) for a,d in table(w.get("dependencies") if isinstance(w,dict) else None).items() if isinstance(d,dict) and d.get("path")}} if isinstance(w,dict) else {}
    return out
def paths(l):
    if not isinstance(l,list):return None
    return [({"path":i["path"]} if isinstance(i,dict) and "path" in i else {}) for i in l]
def sources(m,tests):
    out={}
    p=m.get("package")
    if isinstance(p,dict):
        pk={}
        if "build" in p:pk["build"]=p["build"]
        a=(((p.get("metadata") or {}).get("semio") or {}) if isinstance(p.get("metadata"),dict) else {})
        if isinstance(a,dict) and "build-script" in a:pk["metadata"]={"semio":{"build-script":a["build-script"]}}
        if pk:out["package"]=pk
    l=m.get("lib")
    if isinstance(l,dict) and "path" in l:out["lib"]={"path":l["path"]}
    for k in (["bin","test","bench","example"] if tests else ["bin"]):
        v=paths(m.get(k))
        if v is not None:out[k]=v
    b=m.get("build-dependencies")
    if isinstance(b,dict) and b:out["build-dependencies"]=b
    tg={}
    for name,owner in table(m.get("target")).items():
        b=owner.get("build-dependencies") if isinstance(owner,dict) else None
        if isinstance(b,dict) and b:tg[name]={"build-dependencies":b}
    if tg:out["target"]=tg
    return out
def project(m,role):
    return {"graph":lambda:graph(m,False),"graph-tests":lambda:graph(m,True),"sources":lambda:sources(m,False),"sources-tests":lambda:sources(m,True)}[role]()
KINDS=["dependencies","build-dependencies","dev-dependencies"]
def apply(root,pointer,value):
    out=json.loads(json.dumps(root));at=out
    for key in pointer[:-1]:at=at.setdefault(key,{})
    if value is None:at.pop(pointer[-1],None)
    else:at[pointer[-1]]=value
    return out
def declared(m,tests):
    for owner in [m]+[o for o in table(m.get("target")).values() if isinstance(o,dict)]:
        for kind in KINDS:
            if kind=="dev-dependencies" and not tests:continue
            for alias,d in table(owner.get(kind)).items():
                if isinstance(d,dict):yield alias,d
def workspace_entry(root,alias):
    d=table(table(root.get("workspace")).get("dependencies")).get(alias)
    if isinstance(d,dict) and d.get("path"):
        return {"path":d["path"],**({"package":d["package"]} if "package" in d else {})}
    return None
def walk(root,crates,owner,tests):
    seen=[];reads=[]
    def visit(name,t):
        if name in seen:return
        seen.append(name)
        for alias,d in declared(crates[name],t):
            if d.get("workspace") is True:
                reads.append(alias)
                e=workspace_entry(root,alias)
                if e:visit(posix_norm(e["path"]),False)
            elif d.get("path"):visit(posix_norm(name+"/"+d["path"]),False)
    visit(owner,tests)
    return sorted(seen),sorted(set(reads))
def posix_norm(path):
    out=[]
    for part in path.split("/"):
        if part=="..":out.pop()
        elif part not in("","."):out.append(part)
    return "/".join(out)
def inheritance(req):
    root,crates=req["root"],req["crates"]
    def reading(r,key):
        owner,tests=key.split(":");members,aliases=walk(r,crates,owner,tests=="1")
        used=sorted({alias for member in members for alias,d in declared(crates[member],member==owner and tests=="1") if d.get("workspace") is True})
        return members,[[alias,workspace_entry(r,alias)] for alias in used]
    keys=[owner+":"+flag for owner in req["owners"] for flag in "01"]
    before={key:reading(root,key) for key in keys}
    out={"closures":{key:before[key][0] for key in keys},"edits":[]}
    for edit in req["edits"]:
        after=apply(root,edit["pointer"],edit["value"])
        now={key:reading(after,key) for key in keys}
        out["edits"].append({"stale":[key for key in keys if now[key][1]!=before[key][1] or key not in now],"closures":{key:now[key][0] for key in keys}})
    return out
req=json.load(sys.stdin)
if "root" in req:print(json.dumps(inheritance(req),sort_keys=True))
else:print(json.dumps([{r:project(m,r) for r in ["graph","graph-tests","sources","sources-tests"]} for m in req["manifests"]],sort_keys=True))
