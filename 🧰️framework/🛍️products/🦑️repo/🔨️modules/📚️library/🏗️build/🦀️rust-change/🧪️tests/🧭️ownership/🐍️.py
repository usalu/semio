import json,os,re,sys
"""Independent recomputation of the Cargo ownership tables from the language-agnostic fixture, with its own small TOML reader (tables, `key = value` pairs, inline tables, string arrays): the crate of each path (manifest directory or mounted source root), the workspace manifest of each crate, the dependencies by package name and the command line of a group. The TypeScript code must give the same answers."""
def parse(text):
    doc={};cur=doc;tables=[]
    for raw in text.split("\n"):
        line=raw.strip()
        if not line or line.startswith("#"): continue
        head=re.match(r"^\[([^\]]+)\]$",line)
        if head:
            cur=doc
            for part in head.group(1).strip().split("."): cur=cur.setdefault(part.strip(),{})
            continue
        key,value=[x.strip() for x in line.split("=",1)]
        cur[key]=value_of(value)
    return doc
def value_of(value):
    if value.startswith("{"):
        body=value[1:-1];out={}
        for part in re.findall(r'([A-Za-z0-9_-]+)\s*=\s*("[^"]*"|true|false)',body): out[part[0]]=value_of(part[1])
        return out
    if value.startswith("["): return re.findall(r'"([^"]*)"',value)
    if value.startswith('"'): return value[1:-1]
    return value=="true"
def norm(p):
    out=[]
    for seg in p.split("/"):
        if seg in ("","."): continue
        if seg=="..": out.pop()
        else: out.append(seg)
    return "/".join(out)
def run(path):
    fx=json.load(open(path,encoding="utf8"));files=fx["files"];docs={p:parse(t) for p,t in files.items() if p.endswith("/Cargo.toml") or p=="Cargo.toml"}
    dirs={};
    for p,d in docs.items():
        if "package" in d: dirs[os.path.dirname(p)]=d["package"]["name"]
    def workspace(directory):
        d=docs[(directory+"/" if directory else "")+"Cargo.toml"]
        if "workspace" in d.get("package",{}): return norm(directory+"/"+d["package"]["workspace"]+"/Cargo.toml")
        at=directory
        while True:
            key=(at+"/" if at else "")+"Cargo.toml"
            if key in docs and "workspace" in docs[key] and "package" not in docs[key] or (key in docs and isinstance(docs[key].get("workspace"),dict) and "members" in docs[key]["workspace"]): return key
            if at=="": return directory+"/Cargo.toml"
            at=os.path.dirname(at)
    owners={};crates={}
    for directory,name in dirs.items():
        d=docs[directory+"/Cargo.toml"];lib=d.get("lib",{}).get("path")
        if lib:
            root=os.path.dirname(norm(directory+"/"+lib))
            if root!=directory and not root.startswith(directory+"/"): owners.setdefault(root,name)
        queue=[norm(directory+"/src/lib.rs")]+([norm(directory+"/"+lib)] if lib else []);seen=set()
        while queue:
            f=queue.pop(0)
            if f in seen: continue
            seen.add(f)
            for m in re.finditer(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]',fx["files"].get(f,"")):
                target=norm(os.path.dirname(f)+"/"+m.group(1));queue.append(target);root=os.path.dirname(target)
                if root!=directory and not root.startswith(directory+"/"): owners.setdefault(root,name)
        needs=set()
        for dep,row in d.get("dependencies",{}).items():
            row=row if isinstance(row,dict) else {}
            target=dirs.get(norm(directory+"/"+row["path"])) if "path" in row else None
            needs.add(target or row.get("package") or dep)
        crates[name]={"workspace":workspace(directory),"needs":sorted(needs),"directory":directory}
    for directory,name in dirs.items(): owners[directory]=name
    def owner_of(p):
        at=os.path.dirname(p)
        while at not in ("","."):
            if at in owners: return owners[at]
            at=os.path.dirname(at)
        return None
    return {"owners":{p:owner_of(p) for p in fx["owners"]},"crates":crates}
print(json.dumps(run(sys.argv[1]),ensure_ascii=False,sort_keys=True))
