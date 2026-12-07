"""Archive idle private test link outputs, preserving their bytes and file modes."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
base = generated / "cs"
assert base.resolve() == base
scripts = "\n".join(f.read_text(errors="replace") for f in ticket.iterdir() if f.is_file() and f.suffix in {".ts",".mjs",".py",".sh",".rs"})
parser = argparse.ArgumentParser()
parser.add_argument("--free-gib",type=float,default=8)
target = parser.parse_args().free_gib * 2**30
cutoff = time.time() - 3*3600
for path in sorted((entry for entry in base.glob("*/repo") if not entry.is_symlink() and entry.is_file()),key=lambda entry:entry.lstat().st_mtime_ns):
    if shutil.disk_usage(base).free > target:
        break
    facts = path.lstat()
    archive = path.with_name("repo.gz")
    if path.resolve()!=path or not stat.S_ISREG(facts.st_mode) or facts.st_nlink!=1 or facts.st_mtime>cutoff or archive.exists() or path.parent.name in scripts:
        continue
    def in_use():
        active = subprocess.run(["/usr/sbin/lsof","-t","--",path],capture_output=True,timeout=10)
        return active.returncode!=1 or bool(active.stdout or active.stderr) or str(path) in subprocess.check_output(["ps","-axo","command="],text=True)
    if in_use():
        continue
    with tempfile.NamedTemporaryFile(dir=path.parent,delete=False) as pending:
        temporary = Path(pending.name)
    try:
        with path.open("rb") as source, gzip.open(temporary,"wb",compresslevel=1) as output:
            shutil.copyfileobj(source,output,1024*1024)
        if temporary.stat().st_blocks * 4 >= facts.st_blocks * 3:
            continue
        with path.open("rb") as source, gzip.open(temporary,"rb") as copy:
            digest = hashlib.file_digest(source,"sha256").hexdigest()
            assert hashlib.file_digest(copy,"sha256").hexdigest()==digest
        current = path.lstat()
        if (current.st_dev,current.st_ino,current.st_ctime_ns)!=(facts.st_dev,facts.st_ino,facts.st_ctime_ns) or in_use():
            continue
        shutil.copystat(path,temporary)
        os.link(temporary,archive)
        with gzip.open(archive,"rb") as published:
            assert hashlib.file_digest(published,"sha256").hexdigest()==digest
        current = path.lstat()
        if (current.st_dev,current.st_ino,current.st_ctime_ns)!=(facts.st_dev,facts.st_ino,facts.st_ctime_ns) or in_use():
            continue
        path.unlink()
        print(json.dumps({"original":str(path.relative_to(generated)),"archive":str(archive.relative_to(generated)),"sha256":digest,"mode":stat.S_IMODE(facts.st_mode),"bytes":facts.st_size,"archived":archive.stat().st_size,"free":shutil.disk_usage(base).free}),flush=True)
    finally:
        temporary.unlink(missing_ok=True)
