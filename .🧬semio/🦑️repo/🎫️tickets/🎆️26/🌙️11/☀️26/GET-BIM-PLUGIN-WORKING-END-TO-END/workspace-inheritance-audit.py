import json, sys, tomllib, os, time
from pathlib import Path
root=Path(sys.argv[1]).resolve(); stage=Path(sys.argv[2]); files=set()
for path in stage.glob("*/stage.json"):
    doc=json.loads(path.read_text()); files.update(x for x in doc.get("objects",{}) if x.endswith("/Cargo.toml") or x=="Cargo.toml")
walked=0; truncated=False
if len(sys.argv)>3 and sys.argv[3]=="nearby":
    deadline=time.monotonic()+8
    roots=[root/"✏️s/🔌️plugins/🧱️block",root/"✏️s/🔌️plugins/🧩️puzzle"]
    sroot=root/"✏️s"
    doc=tomllib.loads((sroot/"Cargo.toml").read_text())
    for member in doc.get("workspace",{}).get("members",[]):
        if isinstance(member,str) and not any(c in member for c in "*?["):
            path=sroot/member/"Cargo.toml"
            if path.is_file(): files.add(str(path.relative_to(root)))
    for subtree in roots:
        for directory,dirs,names in os.walk(subtree,followlinks=False):
            walked+=1; dirs[:]=[d for d in dirs if d not in ("target","node_modules",".git") and not (Path(directory)/d).is_symlink()]
            if walked>12000 or time.monotonic()>deadline: truncated=True; break
            if "Cargo.toml" in names: files.add(str((Path(directory)/"Cargo.toml").relative_to(root)))
        if truncated: break
errors=[]; missing=[]; checked=0; owners=set()
for name in sorted(files):
    file=root/name
    try:
        data=tomllib.loads(file.read_text()); workspace=data.get("package",{}).get("workspace"); owner=None
        if workspace is not None:
            candidate=(file.parent/workspace/"Cargo.toml").resolve()
            if not candidate.is_relative_to(root): raise ValueError("workspace escapes overlay")
            owner=(candidate,tomllib.loads(candidate.read_text()))
        else:
            for directory in (file.parent,*file.parent.parents):
                if not directory.is_relative_to(root): break
                candidate=directory/"Cargo.toml"
                if candidate.is_file():
                    current=data if candidate==file else tomllib.loads(candidate.read_text())
                    if "workspace" in current: owner=(candidate,current); break
        dependencies=[]
        def visit(obj,at=""):
            if not isinstance(obj,dict): return
            for key,val in obj.items():
                if key in ("dependencies","dev-dependencies","build-dependencies") and isinstance(val,dict):
                    dependencies.extend((dep,at+key) for dep,spec in val.items() if isinstance(spec,dict) and spec.get("workspace") is True)
                elif key=="target" and isinstance(val,dict):
                    for target,section in val.items(): visit(section,"target."+target+".")
        visit(data)
        if not dependencies: continue
        checked+=1
        if owner is None: errors.append([name,"no workspace ancestor"]); continue
        owners.add(str(owner[0].relative_to(root))); available=owner[1].get("workspace",{}).get("dependencies",{})
        if not isinstance(available,dict): raise ValueError("invalid workspace dependencies")
        missing.extend([name,str(owner[0].relative_to(root)),section,dep] for dep,section in dependencies if dep not in available)
    except (OSError,ValueError,TypeError,tomllib.TOMLDecodeError) as e: errors.append([name,str(e)])
print(json.dumps({"scope":"staged writes plus literal s-root members and bounded Block/Puzzle subtrees" if len(sys.argv)>3 else "staged manifest writes only; nearest ancestor approximation","walkedDirectories":walked,"truncated":truncated,"manifests":len(files),"withInheritance":checked,"owners":sorted(owners),"missing":missing,"errors":errors},ensure_ascii=False,indent=2)); sys.exit(bool(missing or errors or truncated))
