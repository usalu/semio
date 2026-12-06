"""🍎 Preserve verified idle macOS generations using transparent filesystem compression."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket/"🗑️generated"
root = Path.home()/".local/share/semio/repo"
assert root == root.resolve()
def sha(path):
    with path.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
def attributes(path):
    keys = subprocess.check_output(["/usr/bin/xattr",path],text=True).splitlines()
    return {k:subprocess.check_output(["/usr/bin/xattr","-px",k,path]) for k in keys if k not in ("com.apple.ResourceFork","com.apple.decmpfs")}
def stamp(info):
    return info.st_dev,info.st_ino,info.st_nlink,info.st_mode,info.st_uid,info.st_gid,info.st_size,info.st_mtime_ns,info.st_ctime_ns
def in_use(path):
    probe=subprocess.run(["/usr/sbin/lsof","-t","--",path],capture_output=True,timeout=10)
    return probe.returncode!=1 or bool(probe.stdout or probe.stderr)
def selected(directory):
    refs=" ".join(p.read_text() for p in root.glob("*.json"))
    return directory.name in refs
free=lambda:shutil.disk_usage(generated).free
before=free()
candidates=sorted((root/"g").glob("*/repo"),key=lambda p:p.stat().st_mtime)
with (root/"install.lock").open("rb") as lock:
    for source in candidates[:-5]:
        if free()>=7*2**30: break
        folder=source.parent
        if not re.fullmatch("[0-9a-f]{64}",folder.name) or source.resolve()!=source or selected(folder): continue
        info=source.lstat()
        if info.st_nlink!=1 or info.st_flags or not stat.S_ISREG(info.st_mode) or in_use(source):continue
        record=json.loads((folder/"pair.json").read_bytes())
        expected=record.get("frontend")
        if record.get("platform")!="darwin" or sha(source)!=expected:continue
        if "com.apple.ResourceFork" in subprocess.check_output(["/usr/bin/xattr",source],text=True).splitlines():continue
        with tempfile.TemporaryDirectory(dir=generated,prefix="packed-install-") as work:
            copy=Path(work)/"repo"
            subprocess.run(["/usr/bin/ditto","--noclone","--hfsCompression",source,copy],check=True)
            cp=copy.stat()
            if cp.st_blocks>=info.st_blocks*0.9 or sha(copy)!=expected:continue
            if (cp.st_mode,cp.st_uid,cp.st_gid,cp.st_size,cp.st_mtime_ns)!=(info.st_mode,info.st_uid,info.st_gid,info.st_size,info.st_mtime_ns) or attributes(copy)!=attributes(source):continue
            if subprocess.run(["/usr/bin/codesign","--verify",str(copy)],capture_output=True).returncode:continue
            try: fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
            except BlockingIOError:continue
            try:
                if selected(folder) or in_use(source) or stamp(source.lstat())!=stamp(info):continue
                os.replace(copy,source)
            finally:fcntl.flock(lock,fcntl.LOCK_UN)
            print(json.dumps({"generation":folder.name,"sha256":expected,"blocksBefore":info.st_blocks,"blocksAfter":cp.st_blocks,"free":free()}),flush=True)
print(json.dumps({"freeBefore":before,"freeAfter":free()}),flush=True)
