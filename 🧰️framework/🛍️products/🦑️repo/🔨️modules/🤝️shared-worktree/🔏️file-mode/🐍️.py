#!/usr/bin/env python3
"""🐍️ Independent oracle of `chmodFileOnlyV1`: reads the vector file on stdin-free argument 1, builds each kind of path in a scratch directory with the standard library, applies the mode only to a regular non-link file and prints one JSON row {changed, after} per case. Python 3.9 compatible, standard library only."""
import json,os,stat,sys,tempfile
vectors=json.load(open(sys.argv[1]))
out=[]
for case in vectors["cases"]:
    root=tempfile.mkdtemp();path=os.path.join(root,"subject");kind=case["kind"]
    if kind=="file": open(path,"w").close();os.chmod(path,case["before"])
    elif kind=="directory": os.mkdir(path);os.chmod(path,case["before"])
    elif kind=="link-to-directory": os.mkdir(path+".t");os.chmod(path+".t",case["before"]);os.symlink(path+".t",path)
    elif kind=="link-to-file": open(path+".t","w").close();os.chmod(path+".t",case["before"]);os.symlink(path+".t",path)
    info=os.lstat(path) if os.path.lexists(path) else None
    changed=info is not None and stat.S_ISREG(info.st_mode)
    if changed: os.chmod(path,case["mode"])
    target=path+".t" if kind.startswith("link") else path
    after=stat.S_IMODE(os.stat(target).st_mode) if os.path.exists(target) else 0
    out.append({"changed":changed,"after":after})
json.dump(out,sys.stdout)
