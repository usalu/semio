"""🔮️ Second reading of the lock vectors: the gaps of a workspace lock by regular expressions alone, as the rule of locks-that-refuse reads it."""
import json,posixpath,re,sys
F=json.load(open(sys.argv[1],encoding="utf8"));T=F["tree"]
def section(text,name):
    found=re.search(r"(?ms)^\["+re.escape(name)+r"\]\n(.*?)(?=^\[|\Z)",text)
    return found.group(1) if found else ""
def rows(text,name):
    return re.findall(r'(?m)^([\w-]+)=(.+)$',section(text,name))
def path(value):
    found=re.search(r'path="([^"]+)"',value)
    return found.group(1) if found else None
def manifest(d):return T[posixpath.join(d,"Cargo.toml")]
def name(d):return re.search(r'name="([^"]+)"',manifest(d)).group(1)
members=[posixpath.join("w",m) for m in re.findall(r'"([^"]+)"',section(T["w/Cargo.toml"],"workspace").split("members=")[1].split("\n")[0])]
shared=dict(rows(T["w/Cargo.toml"],"workspace.dependencies"))
def needs(d):
    for key,value in rows(manifest(d),"dependencies"):
        base,row=(("w",shared[key]) if "workspace=true" in value else (d,value))
        target=posixpath.normpath(posixpath.join(base,path(row))) if path(row) else None
        yield (name(target) if target else key),target,"optional=true" in value
def gaps(lock):
    if lock is None:return [{"manifest":"w/Cargo.toml","lock":"w/Cargo.lock","crate":""}]
    held={}
    for block in lock.split("[[package]]\n")[1:]:
        held[re.match(r'name = "([^"]+)"',block).group(1)]=set(re.findall(r'(?m)^ "([^" ]+)',block))
    found,seen,todo=[],set(),list(members)
    while todo:
        d=todo.pop()
        if d in seen:continue
        seen.add(d);own=name(d);file=posixpath.join(d,"Cargo.toml")
        if own not in held:found.append({"manifest":file,"lock":"w/Cargo.lock","crate":own})
        for wanted,target,optional in needs(d):
            if own in held and not optional and wanted not in held[own]:found.append({"manifest":file,"lock":"w/Cargo.lock","crate":own,"dependency":wanted})
            if target and not optional:todo.append(target)
    return found
failures=[row["id"] for row in F["locks"] if gaps(row["lock"])!=row["gaps"]]
print(json.dumps({"cases":len(F["locks"]),"failures":failures}))
