"""🧷️ Gives the frozen workspace a node_modules of its own: external packages link to the installed store, workspace packages link into the frozen tree."""
import os,sys
from pathlib import Path
live,frozen=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
target=frozen/"node_modules"
store=target.resolve() if target.is_symlink() else Path((target/".store").read_text())
if target.is_symlink(): target.unlink()
target.mkdir(exist_ok=True);(target/".store").write_text(str(store))
missing=[];counts=[0,0]
def place(source,destination):
    real=Path(os.path.realpath(source));inside=str(real).startswith(str(live)+"/") and "/node_modules" not in str(real)
    if inside:
        to=frozen/real.relative_to(live)
        if not to.exists(): missing.append(str(real.relative_to(live)));to=real
        counts[1]+=1
    else: to=source;counts[0]+=1
    if destination.is_symlink(): destination.unlink()
    destination.symlink_to(to)
for entry in sorted(store.iterdir()):
    if entry.name==".store": continue
    if entry.name.startswith("@") and not entry.is_symlink():
        (target/entry.name).mkdir(exist_ok=True)
        for child in entry.iterdir(): place(child,target/entry.name/child.name)
    else: place(entry,target/entry.name)
print("external",counts[0],"workspace",counts[1],"missing in frozen",len(missing));print("\n".join(missing[:15]))
nested=0
for folder,names,files in os.walk(frozen):
    for name in list(names):
        path=Path(folder)/name
        if name!="node_modules" or path==target: continue
        names.remove(name)
        if path.is_symlink():
            real=Path(os.path.realpath(path))
            path.unlink();path.mkdir()
            children=[(c,path/c.name) for c in real.iterdir()] if real.is_dir() else []
        else: children=[(c,c) for c in path.iterdir()]
        for source,destination in children:
            if source.name.startswith("@") and not source.is_symlink() and source.is_dir():
                destination.mkdir(exist_ok=True)
                for child in list(source.iterdir()): place(Path(os.path.realpath(child)),destination/child.name)
            elif source.is_symlink() or source.parent!=path: place(Path(os.path.realpath(source)),destination)
        nested+=1
    names[:]=[n for n in names if n not in("target",".cache",".git") and not (Path(folder)/n).is_symlink()]
print("nested folders",nested)
import re,shutil
owned=set(re.findall(r'"node_modules/((?:@[^/"]+/)?[^/"]+)/',(frozen/"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📇️layout.json").read_text()))
for name in sorted(owned):
    path=target/name
    if path.is_symlink():
        real=Path(os.path.realpath(path));path.unlink();shutil.copytree(real,path,symlinks=True)
print("copied packages",sorted(owned))
