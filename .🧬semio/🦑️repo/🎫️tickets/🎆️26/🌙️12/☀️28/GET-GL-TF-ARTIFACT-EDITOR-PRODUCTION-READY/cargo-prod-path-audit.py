from pathlib import Path
import collections, tomllib
root=Path.cwd()
gltf=root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf"
paths=[gltf / "🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml",gltf / "🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml"]
cache={}
def read(path):
 path=path.resolve()
 if path not in cache: cache[path]=tomllib.loads(path.read_text())
 return cache[path]
def workspace(path,doc):
 spec=doc.get("package",{}).get("workspace")
 if spec: return (path.parent / spec / "Cargo.toml").resolve()
 for parent in path.parents:
  candidate=parent / "Cargo.toml"
  if candidate.exists() and "workspace" in read(candidate):return candidate.resolve()
 return None
def edges(path,root_deps):
 doc=read(path); ws=workspace(path,doc); registry=read(ws).get("workspace",{}).get("dependencies",{}) if ws else {}
 groups=[doc.get("dependencies",{}),doc.get("build-dependencies",{})]
 if root_deps: groups.append(doc.get("dev-dependencies",{}))
 for target in doc.get("target",{}).values():
  groups.extend([target.get("dependencies",{}),target.get("build-dependencies",{})])
  if root_deps:groups.append(target.get("dev-dependencies",{}))
 found=[];missing=[]
 for group in groups:
  for alias,spec in group.items():
   if not isinstance(spec,dict):continue
   base=path.parent
   if spec.get("workspace"):
    spec=registry.get(alias,{})
    if not isinstance(spec,dict):continue
    base=ws.parent
   if "path" not in spec:continue
   manifest=(base / spec["path"] / "Cargo.toml").resolve()
   if not manifest.exists():missing.append(str(manifest));continue
   found.append(manifest)
 return found,missing
for start in paths:
 for dev in [False,True]:
  q=collections.deque([(start.resolve(),[start.resolve()])]);seen=set();missing=[];answer=None
  while q:
   path,chain=q.popleft()
   if path in seen:continue
   seen.add(path);doc=read(path);name=doc.get("package",{}).get("name","")
   if name=="semio-plugin-operation":answer=chain;break
   more,absent=edges(path,dev and path==start.resolve());missing.extend(absent)
   for dep in more:
    if dep not in seen:q.append((dep,chain+[dep]))
  print("ROOT",read(start)["package"]["name"],"root_dev",dev,"visited",len(seen),"unresolved",len(missing))
  if answer:
   for path in answer:print("EDGE",read(path)["package"]["name"],path.relative_to(root))
  for path in missing[:5]:print("MISSING",path)
