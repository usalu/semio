from collections import Counter, deque
from functools import cache
from pathlib import Path
import json
import sys
import tomllib

root=Path(sys.argv[1]).resolve()
start=root/sys.argv[2]/"Cargo.toml"
fields=("dependencies","dev-dependencies","build-dependencies")
faults=[]
counts=Counter()

@cache
def read(p):
    return tomllib.loads(p.read_text(encoding="utf-8"))

def show(p):
    return str(p.relative_to(root)) if p.is_relative_to(root) else str(p)

def groups(data):
    for section in fields:
        yield section,data.get(section,{})
    for target,section in data.get("target",{}).items():
        if isinstance(section,dict):
            for name in fields:
                yield f"{target}.{name}",section.get(name,{})
    for registry,section in data.get("patch",{}).items():
        yield f"patch.{registry}",section

def donor(p,data):
    if explicit:=data.get("package",{}).get("workspace"):
        return (p.parent/explicit/"Cargo.toml").resolve()
    for parent in p.parents:
        f=parent/"Cargo.toml"
        if f.is_file() and "workspace" in read(f):
            return f
    return None

pending=deque([start])
for entry in read(start)["workspace"].get("members",[]):
    hits=list(start.parent.glob(entry)) if any(c in entry for c in "*?[") else [start.parent/entry]
    if not hits:
        faults.append(["missing workspace pattern",entry])
    pending.extend((hit/"Cargo.toml").resolve() for hit in hits)
seen=set()
while pending:
    p=pending.popleft()
    if p in seen:
        continue
    seen.add(p)
    if not p.is_file():
        faults.append(["missing workspace member",show(p)])
        continue
    data=read(p)
    counts["manifests"]+=1
    for use, deps in groups(data):
        for alias, spec in deps.items():
            source=p
            if not isinstance(spec,dict):
                continue
            if spec.get("workspace"):
                source=donor(p,data)
                if source is None or not source.is_file():
                    faults.append(["missing inheritance workspace",show(p),use,alias])
                    continue
                spec=read(source).get("workspace",{}).get("dependencies",{}).get(alias)
                if spec is None:
                    faults.append(["missing inherited dependency",show(p),use,alias,show(source)])
                if not isinstance(spec,dict):
                    continue
            if "path" not in spec:
                continue
            dest=(source.parent/spec["path"]/"Cargo.toml").resolve()
            counts["paths"]+=1
            if not dest.is_file():
                faults.append(["missing dependency manifest",show(p),use,alias,show(dest)])
                continue
            declared=read(dest).get("package",{}).get("name")
            if declared!=spec.get("package",alias):
                faults.append(["dependency package mismatch",show(p),use,alias,show(dest),declared])
            pending.append(dest)
print(json.dumps(dict(workspace=show(start),counts=counts,faults=faults),ensure_ascii=False))
