import pathlib, tomllib, re
root=pathlib.Path.cwd()
base=root/"✏️s/🔌️plugins/📕️norm"
imports=re.compile(r'\b(semio_s_artifact_norm_[a-z0-9_]+)\s*::')
modules=re.compile(r'(?m)((?:\s*#\[[^\n]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z_0-9]*)\s*;')
pathattr=re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
found=[]
packages=0
files=0
checked=0
locks=[]
for path in [root/"Cargo.lock",root/"✏️s/Cargo.lock",root/"🌎️hub/Cargo.lock"]:
    try: locks.append((path,{p["name"]:p for p in tomllib.loads(path.read_text()).get("package",[])}))
    except (OSError,tomllib.TOMLDecodeError): pass
for mf in base.rglob("Cargo.toml"):
    try: doc=tomllib.loads(mf.read_text()); name=doc.get("package",{}).get("name","")
    except (OSError,tomllib.TOMLDecodeError): continue
    if not name.startswith("semio-s-artifact-norm-") or "inference" not in name: continue
    lib=doc.get("lib",{}).get("path","src/lib.rs")
    start=(mf.parent/lib).resolve()
    if not start.is_file(): continue
    deps={k.replace("-","_") for k in doc.get("dependencies",{})}
    for sec in doc.get("target",{}).values(): deps|={k.replace("-","_") for k in sec.get("dependencies",{})}
    packages+=1
    for lock,rows in locks:
        if name not in rows: continue
        declared={k for k in doc.get("dependencies",{}) if k.startswith("semio-s-artifact-norm-")}
        actual={x.split()[0] for x in rows[name].get("dependencies",[])}
        for missing in sorted(declared-actual): print("LOCK-CANDIDATE",name,str(lock.relative_to(root)),missing)
    seen=set(); queue=[start]
    while queue:
        file=queue.pop()
        if file in seen or not file.is_file(): continue
        seen.add(file); files+=1
        text=file.read_text(errors="replace")
        for m in imports.finditer(text):
            checked+=1
            key=m.group(1)
            if key not in deps and key!=name.replace("-","_"):
                found.append((name,str(mf.relative_to(root)),str(file.relative_to(root)),text.count("\n",0,m.start())+1,key))
        for m in modules.finditer(text):
            attrs=m.group(1)
            if re.search(r'cfg\s*\(\s*(?:test|target_|feature)',attrs): continue
            path=pathattr.search(attrs)
            choices=[file.parent/path.group(1)] if path else [file.parent/(m.group(2)+".rs"),file.parent/m.group(2)/"mod.rs"]
            for candidate in choices:
                if candidate.is_file(): queue.append(candidate.resolve()); break
for row in found: print("\t".join(map(str,row)))
print("packages, files, explicit imports, candidate imports:",packages,files,checked,len(found))
