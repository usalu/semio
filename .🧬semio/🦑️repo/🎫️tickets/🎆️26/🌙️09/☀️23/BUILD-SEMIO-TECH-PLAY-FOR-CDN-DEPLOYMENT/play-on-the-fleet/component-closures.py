"""📏️ Size of every play component: own crates and code lines in the path closure of its component crate (normal and build dependencies, optional ones counted), read from the manifests; marks closures that hold glTF or the renderer and compares each workspace lock with the closure. Usage: python3 component-closures.py <checkout> [<json output>] [--extensions: without the hub]."""
import json,os,re,subprocess,sys
try:import tomllib
except ImportError:from pip._vendor import tomli as tomllib
root=os.path.abspath(sys.argv[1]);cache={};lines={}
release=json.load(open(f"{root}/🏢️semio-tech/🎡️play/📋️project.json",encoding="utf8"))["targets"]["build"]["metadata"]["semio"]["release"]
def toml(d):
    if d not in cache:
        try:cache[d]=tomllib.loads(open(d+"/Cargo.toml",encoding="utf8").read())
        except (OSError,tomllib.TOMLDecodeError):cache[d]=None
    return cache[d]
def workspace(d):
    while len(d)>=len(root):
        m=toml(d)
        if m and "workspace" in m:return d,m["workspace"]
        d=os.path.dirname(d)
    return root,(toml(root) or {}).get("workspace",{})
def deps(d):
    m=toml(d)
    if not m:return
    tables=[m.get("dependencies",{}),m.get("build-dependencies",{})]
    for t in m.get("target",{}).values():tables+=[t.get("dependencies",{}),t.get("build-dependencies",{})]
    for t in tables:
        for name,v in t.items():
            if not isinstance(v,dict):continue
            if v.get("workspace"):
                w,ws=workspace(d);v=ws.get("dependencies",{}).get(name)
                if isinstance(v,dict) and "path" in v:yield os.path.normpath(os.path.join(w,v["path"]))
            elif "path" in v:yield os.path.normpath(os.path.join(d,v["path"]))
def closure(d):
    seen={d};todo=[d];lost=[]
    while todo:
        for x in deps(todo.pop()):
            if x in seen:continue
            if toml(x) is None:lost.append(x);continue
            seen.add(x);todo.append(x)
    return seen,lost
def size(d):
    if d not in lines:
        m=toml(d);p=os.path.join(d,m.get("lib",{}).get("path","src/lib.rs"))
        try:lines[d]=sum(1 for _ in open(p,encoding="utf8",errors="replace"))
        except OSError:lines[d]=0
    return lines[d]
rows=[]
for p in release["passes"]:
    if "--extensions" in sys.argv and len(p["components"])>1:continue
    ws=os.path.dirname(os.path.join(root,p["workspace"]));hub=len(p["components"])>1
    members=[]
    if hub:
        out=subprocess.run(["git","-C",ws,"ls-files","-z","--","*Cargo.toml"],capture_output=True,check=True).stdout.decode().split("\0")
        members=[os.path.dirname(os.path.join(ws,x)) for x in out if x]
    lock={x["name"] for x in tomllib.loads(open(ws+"/Cargo.lock",encoding="utf8").read()).get("package",[])}
    for c in p["components"]:
        if hub:
            hit=[d for d in members if (toml(d) or {}).get("package",{}).get("name")==f"semio-hub-{c}-component"]
            if not hit:rows.append({"component":c,"error":"crate not found"});continue
            start=hit[0]
        else:start=next((d for d in(ws+"/🧩️component/📦️packages/🦀️rust",ws) if (toml(d) or {}).get("package")),ws)
        seen,lost=closure(start);names={(toml(d).get("package") or {}).get("name") for d in seen}-{None}
        rows.append({"component":c,"crate":(toml(start).get("package") or {}).get("name"),"workspace":os.path.relpath(ws,root),"crates":len(names),"lines":sum(map(size,seen)),"notInLock":len(names-lock),"lost":len(lost),"gltf":sum("gltf" in n for n in names),"renderer":sum("render" in n for n in names),"names":sorted(names)})
rows.sort(key=lambda r:r.get("crates",1e9))
for r in rows:print({k:v for k,v in r.items() if k not in("names","workspace")})
if len(sys.argv)>2 and not sys.argv[2].startswith("--"):json.dump(rows,open(sys.argv[2],"w"),ensure_ascii=False)
