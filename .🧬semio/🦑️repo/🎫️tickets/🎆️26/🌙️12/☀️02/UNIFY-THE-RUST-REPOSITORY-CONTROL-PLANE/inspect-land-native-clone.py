"""Inspect the logical tree without traversing links."""
import hashlib, json, os, stat, sys
from pathlib import Path
root=Path(sys.argv[1]);rows=[]
for directory,dirs,files in os.walk(root,followlinks=False):
    for name in sorted(dirs+files):
        path=Path(directory)/name;s=path.lstat();kind=stat.S_IFMT(s.st_mode)
        data=os.readlink(path) if path.is_symlink() else hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else ""
        rows.append((str(path.relative_to(root)),kind,stat.S_IMODE(s.st_mode),data))
rows.sort();print(json.dumps(dict(entries=len(rows),digest=hashlib.sha256(json.dumps(rows,ensure_ascii=False).encode()).hexdigest())))
