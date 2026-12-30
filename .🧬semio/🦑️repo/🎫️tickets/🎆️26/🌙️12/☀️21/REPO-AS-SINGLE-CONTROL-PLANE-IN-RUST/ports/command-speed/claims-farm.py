"""🪞️ A mirror of the repository to run TypeScript tests against the patched files of claims-sim.py: copies of the patched files and of every module that imports them, links for the rest. python3 -I -B claims-farm.py <the same scratch folder>."""
import os, shutil, sys
REPO=os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(REPO,"CLAUDE.md")):
    REPO=os.path.dirname(REPO)
S=os.path.abspath(sys.argv[1])
TREE, FARM = S+"/tree", S+"/farm"
def clear(path):
    if os.path.islink(path): os.unlink(path)
    elif os.path.isdir(path):
        for name in os.listdir(path): clear(os.path.join(path,name))
        os.rmdir(path)
    elif os.path.exists(path): os.remove(path)
clear(FARM)
files={}
for d,_,names in os.walk(TREE):
    for name in names:
        rel=os.path.relpath(os.path.join(d,name),TREE)
        if rel!="CLAUDE.md" and not rel.startswith(".🧬semio"): files[rel]=os.path.join(TREE,rel)
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
import re
imports=re.compile(r"""(?:from\s*|import\s*\(\s*|import\s+)["'](\.[^"']+)["']""")
def importers():
    found={}
    for base,folders,names in os.walk(os.path.join(REPO,"🧰️framework")):
        folders[:]=[f for f in folders if f not in ("node_modules",".git","secrets","target")]
        for name in names:
            if name.endswith(".ts"):
                path=os.path.join(base,name); rel=os.path.relpath(path,REPO)
                with open(path,encoding="utf-8",errors="ignore") as handle: text=handle.read()
                for spec in imports.findall(text):
                    found.setdefault(os.path.normpath(os.path.join(os.path.dirname(rel),spec)),set()).add(rel)
    return found
graph,queue=importers(),list(files)
while queue:
    for rel in graph.get(queue.pop(),()):
        if rel not in files:
            files[rel]=os.path.join(REPO,rel); queue.append(rel)
for rel in (B+"🚉️land/🟦️.ts", B+"🚉️land/📖️texts/🟦️.ts", B+"🏷️claims/🟦️.ts", B+"🚉️land/🛎️claims/🧪️tests/🟦️.ts", B+"🏷️claims/🧪️tests/🟦️.ts", "🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🟦️.ts"):
    files.setdefault(rel, os.path.join(REPO,rel))
dirs={""}
for rel in files:
    parts=rel.split("/")[:-1]
    for i in range(len(parts)): dirs.add("/".join(parts[:i+1]))
for d in sorted(dirs,key=len):
    target=os.path.join(FARM,d); os.makedirs(target,exist_ok=True)
    real=os.path.join(REPO,d)
    for name in os.listdir(real) if os.path.isdir(real) else []:
        rel=(d+"/"+name) if d else name
        if rel not in dirs and rel not in files and name!=".git" and not name.startswith(".env") and name!="secrets":
            os.symlink(os.path.join(real,name),os.path.join(target,name))
for rel,source in files.items():
    shutil.copy(source,os.path.join(FARM,rel))
print(len(files),"real files")
