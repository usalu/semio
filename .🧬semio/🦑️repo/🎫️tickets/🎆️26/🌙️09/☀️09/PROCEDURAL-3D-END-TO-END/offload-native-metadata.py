"""📚 Preserve cold native test metadata in the ticket's verified fleet scratch."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import os
import shutil
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
scratch = Path((generated/"native-test-scratch.path").read_text().strip()).resolve(strict=True)
if (scratch/".owner").read_text() != str(generated) or shutil.disk_usage(scratch).free < 12 << 30:
    raise RuntimeError("Native metadata requires the ticket's owned fleet scratch")
anchor = (generated/"current-generation3d-app-laws-editor-unit.log").stat()
start = getattr(anchor, "st_birthtime", anchor.st_ctime)
def signature(p):
    s=p.lstat()
    return s.st_ino,s.st_mtime_ns,s.st_size,s.st_nlink
def checksum(p):
    h=hashlib.sha256()
    with p.open("rb") as f:
        for data in iter(lambda:f.read(1<<20),b""):h.update(data)
    return h.digest()
def offload(p):
    original=signature(p)
    if p.is_symlink() or original[3]!=1 or original[2] < 256 << 10 or not start < original[1] / 1e9 < time.time()-450: return 0
    output=scratch/'metadata'/p.relative_to(generated).parts[0]/str(original[1])/p.name
    output.parent.mkdir(exist_ok=True, parents=True)
    temp=p.with_suffix('.metadata-relocating')
    if temp.exists():return 0
    if not output.exists():
        partial=output.with_suffix(".partial")
        shutil.copy2(p,partial)
        os.replace(partial,output)
    if checksum(p)!=checksum(output) or signature(p)!=original:
        output.unlink()
        return 0
    temp.symlink_to(output)
    if signature(p)!=original:
        temp.unlink()
        output.unlink()
        return 0
    os.replace(temp,p)
    return original[2]
paths=[]
for target in ['native-session','native-app-laws']:
    paths.extend((generated/target/'build/prototype/build').glob('*/*/out/*.rmeta'))
total=count=0
with ThreadPoolExecutor(max_workers=4) as pool:
    for size in pool.map(offload,sorted(paths,key=lambda p:p.lstat().st_size,reverse=True)):
        if size:
            total+=size
            count+=1
            if count%25==0:print(count,total,flush=True)
print("verified metadata archives",count,total)
