from pathlib import Path
import tomllib,collections
roots=[Path("🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/📦️packages/🦀️rust/Cargo.toml"),Path("🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/Cargo.toml")]
seen=set();missing={};queue=collections.deque(roots)
while queue:
 p=queue.popleft().resolve()
 if p in seen:continue
 seen.add(p)
 if not p.is_file():continue
 d=tomllib.loads(p.read_text());scopes=[(k,d.get(k,{})) for k in ("dependencies","dev-dependencies","build-dependencies")]
 for target,v in d.get("target",{}).items():
  scopes.extend((target+":"+k,v.get(k,{})) for k in ("dependencies","dev-dependencies","build-dependencies"))
 for scope,deps in scopes:
  for name,dep in deps.items():
   if not isinstance(dep,dict) or "path" not in dep:continue
   child=(p.parent/dep["path"]/"Cargo.toml").resolve()
   if child.is_file():queue.append(child)
   else:missing.setdefault(str(child),[]).append((str(p),scope,name))
print("manifests",len(seen),"missing",len(missing))
for m,uses in missing.items():
 print("MISSING",m)
 for p,scope,n in uses:print(" ",scope,n,p)
