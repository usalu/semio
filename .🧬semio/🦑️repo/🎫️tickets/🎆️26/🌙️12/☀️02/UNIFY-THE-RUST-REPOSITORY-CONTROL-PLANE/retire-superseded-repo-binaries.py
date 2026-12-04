"""🧹 Release superseded, ticket-local Cargo executable copies under each profile lock."""
import fcntl
import os
from pathlib import Path
import re
import stat
import subprocess
import time

base=Path(__file__).resolve().parent/"🗑️generated"
now=time.time()
live=subprocess.run(["ps","-axo","comm="],capture_output=True,text=True,check=True)
active={line.strip() for line in live.stdout.splitlines()}
for profile in (base/"entry/debug",base/"optimized/release"):
    if profile.resolve()!=profile or not profile.is_dir():
        continue
    with (profile/".cargo-lock").open("rb") as lock:
        try:
            fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        except BlockingIOError:
            print("busy",profile.parent.name)
            continue
        artifacts=sorted((p for p in (profile/"deps").glob("repo-*") if re.fullmatch(r"repo-[a-f0-9]{16}",p.name)),key=lambda p:p.stat().st_mtime,reverse=True)
        freed=0
        count=0
        for p in artifacts[3:]:
            info=p.lstat()
            if now-info.st_mtime<3600 or info.st_nlink!=1 or not stat.S_ISREG(info.st_mode) or not info.st_mode&stat.S_IXUSR or str(p) in active:
                continue
            p.unlink()
            freed+=info.st_blocks*512
            count+=1
        print(profile.parent.name,count,"retired,",freed//2**20,"MiB of allocated file blocks")
