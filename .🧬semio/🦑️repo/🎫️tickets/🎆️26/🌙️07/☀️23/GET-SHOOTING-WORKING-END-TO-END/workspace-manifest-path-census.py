import glob, json, pathlib, tomllib
base=pathlib.Path.cwd()
starts=["Cargo.toml","🌎️hub/Cargo.toml","🧰️framework/Cargo.toml"]
todo=[base/p for p in starts]; seen=set(); missing={}; errors=[]; unmatched=[]
def put(p, where):
 p=p.resolve()
 if p.is_dir(): p=p/"Cargo.toml"
 if not p.is_file(): missing.setdefault(str(p.relative_to(base)) if p.is_relative_to(base) else str(p),[]).append(where)
 elif p not in seen: todo.append(p)
def dependencies(v, manifest, label):
 if not isinstance(v,dict): return
 for name, row in v.items():
  if isinstance(row,dict) and isinstance(row.get("path"),str):
   put(manifest.parent/row["path"],str(manifest.relative_to(base))+":"+label+":"+name)
while todo:
 p=todo.pop().resolve()
 if p in seen: continue
 seen.add(p)
 try:
  with p.open("rb") as f: data=tomllib.load(f)
 except Exception as e:
  errors.append([str(p),str(e)]);continue
 ws=data.get("workspace",{})
 for member in ws.get("members",[]):
  pattern=str(p.parent/member)
  matches=glob.glob(pattern)
  if not matches and glob.has_magic(member): unmatched.append([str(p.relative_to(base)),member])
  if not matches and not glob.has_magic(member): put(pathlib.Path(pattern),str(p.relative_to(base))+":member")
  for m in matches: put(pathlib.Path(m),str(p.relative_to(base))+":member")
 dependencies(ws.get("dependencies"),p,"workspace.dependencies")
 for section in ("dependencies","dev-dependencies","build-dependencies"): dependencies(data.get(section),p,section)
 for target,values in data.get("target",{}).items():
  if isinstance(values,dict):
   for section in ("dependencies","dev-dependencies","build-dependencies"): dependencies(values.get(section),p,"target."+target+"."+section)
out={"manifests":len(seen),"missing":missing,"unmatchedGlobs":unmatched,"parseErrors":errors}
print(json.dumps(out,ensure_ascii=False,indent=2))
