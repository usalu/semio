"""🔎 Conservatively trace local normal/build dependencies from block exchange to hubs."""
import json
import tomllib
from collections import deque
from pathlib import Path

root = Path.cwd()
block = root / '✏️s/🔌️plugins/🧱️block'
start = (block/'🔨️modules/🔀️exchange/📦️packages/🦀️rust/Cargo.toml').resolve()
target = (block/'🌉️hubs/📦️packages/🦀️rust/Cargo.toml').resolve()
cache = {}
def manifest(path):
    if path not in cache:
        try: cache[path] = tomllib.loads(path.read_text())
        except (OSError, ValueError): cache[path] = None
    return cache[path]
def workspace(path, data):
    explicit=data.get('package',{}).get('workspace')
    if explicit: return (path.parent/explicit/'Cargo.toml').resolve()
    for folder in path.parents:
        candidate=folder/'Cargo.toml'; document=manifest(candidate)
        if document and 'workspace' in document: return candidate
    return None
def tables(data):
    yield from (data.get(key,{}) for key in ('dependencies','build-dependencies'))
    for cfg in data.get('target',{}).values():
        yield from (cfg.get(key,{}) for key in ('dependencies','build-dependencies'))
queue=deque([(start,[start])]); visited=set(); missing=[]; cycle=None
while queue:
    path,chain=queue.popleft()
    if path in visited: continue
    visited.add(path)
    if path==target: cycle=chain; break
    data=manifest(path)
    if data is None: missing.append(str(path.relative_to(root)) if path.is_relative_to(root) else str(path)); continue
    ws=workspace(path,data); wd=(manifest(ws) or {}).get('workspace',{}).get('dependencies',{}) if ws else {}
    for table in tables(data):
        for alias,dep in table.items():
            if not isinstance(dep,dict): continue
            base=path.parent
            if dep.get('workspace'):
                dep=wd.get(alias)
                if dep is None: missing.append(f'{path.relative_to(root)}: inherited {alias}'); continue
                if not isinstance(dep,dict): continue
                base=ws.parent
            if 'path' in dep: queue.append(((base/dep['path']/'Cargo.toml').resolve(),chain+[(base/dep['path']/'Cargo.toml').resolve()]))
print(json.dumps({'visited':len(visited),'exchange_to_hubs':None if cycle is None else [str(p.relative_to(root)) for p in cycle], 'unresolved':sorted(set(missing))},ensure_ascii=False,indent=2))
