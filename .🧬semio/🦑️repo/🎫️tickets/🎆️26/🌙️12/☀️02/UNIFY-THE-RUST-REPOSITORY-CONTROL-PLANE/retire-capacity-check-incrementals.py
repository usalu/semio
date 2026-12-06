"""🧹 Retire only the two inactive derivative capacity check incremental trees."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import json
import os
import shutil
import stat
import subprocess

base=Path(__file__).resolve().parent/"🗑️generated"
cache=base/"cap-child-cross"
assert cache.resolve(strict=True)==cache and (cache/"CACHEDIR.TAG").is_file()
profiles=[cache/"debug",cache/"aarch64-unknown-linux-musl/debug",cache/"x86_64-pc-windows-gnu/debug"]
targets=[profile/"incremental" for profile in profiles[1:]]
with ExitStack() as locks:
    paths=[path for profile in profiles for path in sorted(profile.glob(".cargo*lock"))]
    for folder in targets:
        assert folder.resolve(strict=True)==folder
        paths.extend(sorted(folder.glob("*/*.lock")))
    for path in paths:
        assert path.resolve(strict=True)==path
        handle=locks.enter_context(os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW),"rb"))
        assert stat.S_ISREG(os.fstat(handle.fileno()).st_mode)
        fcntl.flock(handle,fcntl.LOCK_EX|fcntl.LOCK_NB)
    active=subprocess.check_output(["ps","-axo","command="],text=True)
    assert not any(str(cache) in row for row in active.splitlines())
    before=shutil.disk_usage(base).free
    rows=[]
    for folder in targets:
        regular=[entry.lstat() for entry in folder.rglob("*")]
        assert all(stat.S_ISREG(entry.st_mode) or stat.S_ISDIR(entry.st_mode) for entry in regular)
        files={}
        for entry in regular:
            if not stat.S_ISREG(entry.st_mode): continue
            key=(entry.st_dev,entry.st_ino)
            stamp,count=files.get(key,(entry,0))
            files[key]=(stamp,count+1)
        reclaim=sum(stamp.st_blocks*512 for stamp,count in files.values() if count==stamp.st_nlink)
        rows.append({"path":str(folder.relative_to(cache)),"exclusiveAllocatedBytes":reclaim,
                     "sharedInodes":sum(count!=stamp.st_nlink for stamp,count in files.values())})
    for folder in targets:
        shutil.rmtree(folder)
    after=shutil.disk_usage(base).free
print(json.dumps({"freeBefore":before,"freeAfter":after,"increasedBytes":after-before,"removed":rows,"locks":len(paths)}))
