"""🧳️Adds to the base copy the files its Cargo manifests reach outside 🧰️framework.
Usage: python3 -I complete-base.py <real tree, read only> <base copy>"""
import os,pathlib,subprocess,sys,tomllib
real,base=map(pathlib.Path,sys.argv[1:3])
todo,seen,copied=[],set(),[]
def bring(path):
    rel=pathlib.Path(os.path.normpath(path)).relative_to(base)
    if (base/rel).exists() or not (real/rel).exists(): return
    (base/rel).parent.mkdir(parents=True,exist_ok=True)
    subprocess.run(["cp","-cR",str(real/rel),str(base/rel)],check=True); copied.append(str(rel))
for folder,folders,files in os.walk(base):
    folders[:]=[f for f in folders if f not in ("node_modules",".cache","target","🗑️generated") and not f.endswith("tickets")]
    if "Cargo.toml" in files: todo.append(pathlib.Path(folder))
while todo:
    here=todo.pop()
    if here in seen: continue
    seen.add(here)
    m=tomllib.loads((here/"Cargo.toml").read_text())
    for up in here.parents:
        if not up.is_relative_to(base): break
        bring(up/"Cargo.toml")
        if (up/"Cargo.toml").is_file(): todo.append(up)
    for scope in [m,m.get("workspace",{}),*m.get("target",{}).values(),*[{"dependencies":v} for v in m.get("patch",{}).values()]]:
        for key in ("dependencies","dev-dependencies","build-dependencies"):
            for e in scope.get(key,{}).values():
                if isinstance(e,dict) and "path" in e:
                    there=pathlib.Path(os.path.normpath(here/e["path"]))
                    bring(there/"Cargo.toml")
                    if (there/"Cargo.toml").is_file(): todo.append(there)
    for kind in ("lib","bin","test","example","bench"):
        v=m.get(kind,[])
        for e in [v] if isinstance(v,dict) else v:
            if "path" in e: bring(here/e["path"])
    p=m.get("package",{})
    if p:
        if isinstance(p.get("build"),str): bring(here/p["build"])
        for name in ("src/lib.rs","src/main.rs","build.rs"): bring(here/name)
print(len(seen),"manifests;",len(copied),"files added")
