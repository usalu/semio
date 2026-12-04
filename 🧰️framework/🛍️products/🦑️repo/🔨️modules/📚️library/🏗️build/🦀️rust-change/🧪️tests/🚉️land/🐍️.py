import json,os,re,sys
"""Independent recomputation of the crates a changeset touches from the language-agnostic fixture: manifests give the packages, workspaces and `#[path]` mounts; a Rust input belongs to the nearest crate directory or mounted root above it, a lock file or workspace manifest to every member of its workspace."""
def main():
    doc=json.load(open(sys.argv[1]));files=doc["files"];pkg={};space={};mount={}
    for path,text in files.items():
        if os.path.basename(path)!="Cargo.toml": continue
        d=os.path.dirname(path);m=re.search(r'\[package\][^\[]*?name\s*=\s*"([^"]+)"',text)
        if m: pkg[d]=m.group(1)
    for d,name in pkg.items():
        up=d
        while True:
            up=os.path.dirname(up)
            t=files.get((up+"/" if up else "")+"Cargo.toml")
            if t is not None and "[workspace]" in t: space[name]=(up+"/" if up else "")+"Cargo.toml";break
            if up=="": space[name]="Cargo.toml";break
        lib=(d+"/src/lib.rs")
        todo=[lib];seen=set()
        while todo:
            f=todo.pop()
            if f in seen or f not in files: continue
            seen.add(f)
            for m in re.finditer(r'#\[path="([^"]+)"\]',files[f]):
                t=os.path.normpath(os.path.join(os.path.dirname(f),m.group(1)));mount[os.path.dirname(t)]=name;todo.append(t)
    def owner(path):
        d=os.path.dirname(path)
        while d not in ("","."):
            if d in pkg: return pkg[d]
            if d in mount: return mount[d]
            d=os.path.dirname(d)
    def blocks(text):
        rows={}
        for block in re.split(r"^\[\[package\]\]\s*$",text or "",flags=re.M)[1:]:
            rows[re.search(r'name = "([^"]+)"',block).group(1)]=re.sub(r"\s+"," ",block).strip()
        return rows
    def changed(before,after,members):
        one,two=blocks(before),blocks(after)
        return [n for n in members if one.get(n)!=two.get(n)]
    out={}
    for case in doc["cases"]:
        found=set()
        for e in case["entries"]:
            p=e["path"];b=os.path.basename(p)
            if not (p.endswith(".rs") or b in ("Cargo.toml","Cargo.lock")): continue
            members=sorted(n for n,w in space.items() if w==(os.path.dirname(p)+"/" if os.path.dirname(p) else "")+"Cargo.toml")
            if b=="Cargo.lock" and members: found.update(changed(files.get(p),e.get("text"),members));continue
            o=owner(p)
            if b=="Cargo.toml": found.update(members)
            if o: found.add(o)
            elif members: found.update(members)
        out[case["name"]]=sorted(found)
    print(json.dumps(out,ensure_ascii=False))
main()
