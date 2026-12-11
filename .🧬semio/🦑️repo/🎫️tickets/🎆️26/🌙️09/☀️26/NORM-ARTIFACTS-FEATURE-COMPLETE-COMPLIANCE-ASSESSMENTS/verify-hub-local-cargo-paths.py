from collections import deque
from functools import lru_cache
from pathlib import Path
import tomllib

workspace = Path("🌎️hub/Cargo.toml").resolve()
@lru_cache(maxsize=None)
def read(path):
    return tomllib.loads(path.read_text())
def manifest(directory):
    return (directory/"Cargo.toml").resolve()
def owner(path, data):
    if "workspace" in data:
        return path
    explicit = data.get("package",{}).get("workspace")
    if explicit:
        return manifest(path.parent/explicit)
    for parent in path.parents:
        candidate=manifest(parent)
        if candidate.is_file() and "workspace" in read(candidate):
            return candidate
def sections(data):
    for group in [data,*data.get("target",{}).values()]:
        for section in ("dependencies","dev-dependencies","build-dependencies"):
            yield from group.get(section,{}).items()
pending=deque([(workspace, workspace, "workspace")])
for pattern in read(workspace)["workspace"]["members"]:
    paths=list(workspace.parent.glob(pattern))
    for member in paths or [workspace.parent/pattern]:
        pending.append((manifest(member),workspace,pattern))
visited=set()
missing={}
while pending:
    path, source, variable=pending.popleft()
    if not path.is_file():
        missing.setdefault(path,set()).add((source,variable))
        continue
    if path in visited: continue
    visited.add(path)
    data=read(path)
    root=owner(path,data)
    for name,value in sections(data):
        if not isinstance(value,dict): continue
        origin=path.parent
        if value.get("workspace"):
            if root is None or not root.is_file():
                continue
            origin=root.parent
            value=read(root)["workspace"].get("dependencies",{}).get(name,{})
        if isinstance(value,dict) and "path" in value:
            pending.append((manifest(origin/value["path"]),path,name))
repo=workspace.parent.parent
for path, entries in sorted(missing.items()):
    print(path.relative_to(repo) if repo in path.parents else path)
    for source,name in sorted(entries):
        print("  referenced by",source.relative_to(repo) if repo in source.parents else source,"as",name)
print(len(visited),"existing Cargo manifests,",len(missing),"unresolved physical manifests")
raise SystemExit(bool(missing))
