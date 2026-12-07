"""💾 Compress the two idle Bazel test images while keeping their original paths and bytes."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import stat
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parent/"🗑️generated"

def idle(path):
    images=plistlib.loads(subprocess.check_output(["hdiutil","info","-plist"]))["images"]
    if any(Path(row.get("image-path","")).resolve()==path for row in images):
        return False
    result=subprocess.run(["lsof","-t","--",str(path)],capture_output=True,timeout=15)
    return result.returncode==1 and not result.stdout and not result.stderr

def identity(row):
    return row.st_dev,row.st_ino,row.st_ctime_ns,row.st_size

def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file,"sha256").hexdigest()

assert sys.platform=="darwin"
for name in ("bzl12.sparseimage","bzl.sparseimage"):
    path=root/name
    previous=path.lstat()
    if not stat.S_ISREG(previous.st_mode) or previous.st_nlink!=1 or not idle(path):
        continue
    with tempfile.TemporaryDirectory(dir=root) as work:
        copy=Path(work)/name
        subprocess.run(["ditto","--hfsCompression",path,copy],check=True)
        new=copy.lstat()
        if new.st_blocks>=previous.st_blocks or new.st_size!=previous.st_size:
            print(json.dumps({"image":name,"unchanged":True,"candidateBlocks":new.st_blocks}),flush=True)
            continue
        assert (new.st_uid,new.st_gid,new.st_mode,new.st_mtime_ns)==(previous.st_uid,previous.st_gid,previous.st_mode,previous.st_mtime_ns)
        expected=digest(path)
        assert digest(copy)==expected
        if not idle(path) or identity(path.lstat())!=identity(previous):
            continue
        copy.replace(path)
        assert digest(path)==expected
        print(json.dumps({"image":name,"sha256":expected,"savedAllocatedBytes":(previous.st_blocks-new.st_blocks)*512}),flush=True)
