"""📦 Compress retired ticket binaries and verify their complete restored bytes."""
from pathlib import Path
import gzip
import hashlib
import json
import os
import shutil
import stat
import subprocess
import time

root=Path(__file__).resolve().parent/"🗑️generated"
source=root/"cs"
def identity(path):
    s=path.stat(follow_symlinks=False)
    return (s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_nlink)
candidates=[]
historic=[path for directory in root.iterdir() if directory.is_dir() and directory.name.endswith(("-release","-debug")) for path in directory.glob("repo") if time.time()-path.stat().st_mtime>3*3600]
for path in [*source.rglob("*"),*historic]:
    if path.name not in ("repo","repo-build","go-run-oracle") or path.is_symlink() or not path.is_file():continue
    facts=path.stat()
    if facts.st_nlink!=1 or facts.st_size<8_000_000 or time.time()-facts.st_mtime<3600:continue
    with path.open("rb") as stream:
        if stream.read(4)!=bytes.fromhex("cffaedfe"):continue
    candidates.append(path)
if candidates:
    checked=subprocess.run(["/usr/sbin/lsof","-nP","-Fn",*candidates],capture_output=True,text=True)
    if checked.returncode not in (0,1):raise RuntimeError(checked.stderr)
    opened={line[1:] for line in checked.stdout.splitlines() if line.startswith("n")}
    used=subprocess.check_output(["ps","-axo","command="],text=True)
    for path in candidates:
        target=path.with_name(path.name+".gz")
        if str(path) in opened or str(path) in used or target.exists():continue
        before=identity(path)
        disk=path.stat().st_blocks*512
        mode=stat.S_IMODE(path.stat().st_mode)
        with path.open("rb") as stream: digest=hashlib.file_digest(stream,"sha256").hexdigest()
        with path.open("rb") as stream,target.open("xb") as out,gzip.GzipFile(fileobj=out,mode="wb",compresslevel=1,mtime=0) as compressed:
            shutil.copyfileobj(stream,compressed,1<<20)
        with gzip.open(target,"rb") as stream: assert hashlib.file_digest(stream,"sha256").hexdigest()==digest
        if before!=identity(path):raise RuntimeError(str(path))
        freed=disk-target.stat().st_blocks*512
        if freed<=0:target.unlink();continue
        with (root/"historical-cli-compression.jsonl").open("a") as log:
            print(json.dumps(dict(path=str(path.relative_to(root)),sha256=digest,mode=mode,freed=freed)),file=log,flush=True)
        path.unlink()
        print(path.relative_to(root),freed,flush=True)
