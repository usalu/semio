import os,re,sys,tomllib
A=os.environ["A"]; N=A.split("/🏅️standards")[0]
def files(root):
    seen,todo=set(),[os.path.normpath(root)]
    while todo:
        f=todo.pop()
        if f in seen: continue
        if not os.path.isfile(f): print("   MISSING",f[-90:]); continue
        seen.add(f); t=open(f,encoding="utf-8").read(); d=os.path.dirname(f)
        for p in re.findall(r'^\s*#\[path = "([^"]+)"\]\s*(?:\n\s*#\[[^\n]*)*\s*(?:pub(?:\([^)]*\))? )?mod \w+;',t,re.M): todo.append(os.path.normpath(os.path.join(d,p)))
    return seen
for base,ds,fs in os.walk(N):
    if "target" in base.split(os.sep): continue
    if "Cargo.toml" not in fs or base==N: continue
    m=tomllib.load(open(base+"/Cargo.toml","rb"))
    if "package" not in m: continue
    norm=lambda s:s.replace("-","_")
    decl={norm(k) for s in ("dependencies","dev-dependencies","build-dependencies") for k in m.get(s,{})}|{norm(m["package"]["name"]),norm(m.get("lib",{}).get("name",""))}
    roots=[m.get("lib",{}).get("path","src/lib.rs")]+[t["path"] for t in m.get("test",[]) if "path" in t]
    used={}
    for r in roots:
        for f in files(os.path.join(base,r)):
            t=open(f,encoding="utf-8").read(); t=re.sub(r"^\s*//.*$","",t,flags=re.M)
            for x in re.findall(r"(?<![\w:\"/.-])(?:::)?((?:semio_\w+|serde_json|serde|tokio|pack))::",t)+re.findall(r"extern crate (\w+)",t): used.setdefault(x,set()).add(f[-60:])
    miss={k:v for k,v in used.items() if k not in decl and k not in("self","alloc","core","std","serde")}
    print(m["package"]["name"],len(used)); 
    for k,v in miss.items(): print("   UNDECLARED",k,sorted(v)[:2])
