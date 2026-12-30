from pathlib import Path
import collections, sys, tomllib
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(".")
manifest=root/"🌎️hub/Cargo.toml"; workspace=tomllib.loads(manifest.read_text())["workspace"]; entries=workspace["dependencies"]
missing=collections.defaultdict(list);count=0
for pattern in workspace["members"]:
 for path in manifest.parent.glob(pattern+"/Cargo.toml"):
  value=tomllib.loads(path.read_text());scopes=[("root",value)]+list(value.get("target",{}).items())
  for scope,body in scopes:
   for section in ("dependencies","dev-dependencies","build-dependencies"):
    for key,dep in body.get(section,{}).items():
     if isinstance(dep,dict) and dep.get("workspace") is True:
      count+=1
      if key not in entries:missing[key].append(str(path))
assert not missing, "missing inherited keys: "+", ".join(sorted(missing))
for key in ("semio-hub-norm-din16798-editor","semio-hub-norm-din16798-viewer","semio-hub-norm-vdi3805-editor","semio-hub-norm-vdi3805-viewer","semio-hub-norm-iso16757-editor","semio-hub-norm-iso16757-viewer","semio-hub-norm-din4108-editor","semio-hub-norm-din4108-viewer"):
 entry=entries[key];target=(manifest.parent/entry["path"])/"Cargo.toml"
 assert tomllib.loads(target.read_text())["package"]["name"]==key, key
print(f"{count} inherited member dependencies resolve; 8 Norm targets match exact package names")
