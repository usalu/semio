import json, tomllib
from pathlib import Path

root=Path.cwd()
start=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/📨️wire/📦️packages/🦀️rust/Cargo.toml'
target='semio-s-artifact-stdio-ifc4x3-templates'
cache={}
def read(p):
 p=p.resolve()
 if p not in cache: cache[p]=tomllib.loads(p.read_bytes().decode())
 return cache[p]
def workspace(p,t):
 declared=t.get('package',{}).get('workspace')
 if declared is not None: return (p.parent/declared/'Cargo.toml').resolve()
 for parent in [p.parent,*p.parent.parents]:
  candidate=parent/'Cargo.toml'
  if candidate.exists() and 'workspace' in read(candidate): return candidate.resolve()
 raise ValueError(f'no workspace: {p}')
def tables(t):
 for key in ('dependencies','build-dependencies'):
  yield t.get(key,{})
 for section in t.get('target',{}).values():
  for key in ('dependencies','build-dependencies'): yield section.get(key,{})
seen=set();todo=[start.resolve()];unresolved=[];found=[]
while todo:
 p=todo.pop()
 if p in seen: continue
 seen.add(p);t=read(p);name=t.get('package',{}).get('name','')
 if name==target: found.append(str(p.relative_to(root)))
 w=workspace(p,t); inherited=read(w).get('workspace',{}).get('dependencies',{})
 for table in tables(t):
  for alias,spec in table.items():
   if not isinstance(spec,dict):continue
   base=p.parent
   if spec.get('workspace'):
    if alias not in inherited: unresolved.append(f'{p.relative_to(root)}:{alias}');continue
    spec=inherited[alias];base=w.parent
   if isinstance(spec,dict) and 'path' in spec:
    child=(base/spec['path']/'Cargo.toml').resolve()
    if not child.is_file():unresolved.append(str(child));continue
    todo.append(child)
print(json.dumps({'start':str(start.relative_to(root)),'visited':len(seen),'target':target,'target_reachable':found,'unresolved':unresolved},ensure_ascii=False))
if found or unresolved: raise SystemExit(1)
