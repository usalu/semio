"""♻️ Drop superseded units from the stopped private application-law cache before relocation."""
import os
from pathlib import Path
import shutil
import subprocess

ticket=Path(__file__).resolve().parent
g=ticket/"🗑️generated"
target=g/"native-app-laws/build/prototype/build"
assert target.is_dir() and not (g/"native-app-laws").is_symlink()
procs=subprocess.check_output(["ps","-A","-o","command="],text=True).splitlines()
assert not any(cmd.startswith("/Users/ueli/.rustup/") and "/bin/cargo test " in cmd and " -p semio-s-composition-laws " in cmd for cmd in procs)
total=count=0
for package in target.iterdir():
    if not package.is_dir() or package.is_symlink(): continue
    variants=[]
    for unit in package.iterdir():
        if not unit.is_dir() or unit.is_symlink() or len(unit.name)!=16 or any(c not in '0123456789abcdef' for c in unit.name):continue
        out=unit/"out"
        if not out.is_dir():continue
        libs=[p for p in out.iterdir() if p.suffix in {".rlib",".rmeta",".dylib"}]
        if not libs:continue
        mtime=max(p.lstat().st_mtime_ns for p in libs)
        physical=sum(p.lstat().st_blocks*512 for p in libs if not p.is_symlink() and p.lstat().st_nlink==1)
        variants.append((mtime,unit,physical))
    for _,unit,n in sorted(variants,reverse=True)[1:]:
        if not n:continue
        shutil.rmtree(unit)
        count+=1
        total+=n
        if count%50==0:print("superseded units",count,"bytes",total,flush=True)
print("pruned",count,total)
