"""🧹 Retire superseded Cargo libraries after confirming both frozen release subjects."""
from contextlib import ExitStack
from hashlib import sha256
from pathlib import Path
import fcntl
import json
import os
import shutil
import stat
import subprocess
import sys

base=Path(__file__).resolve().parent/"🗑️generated"
source="48d2412e18e63ac5fa6624dead51a0de2644f2ecc5484c4abd1da52e2f37f7bd"
targets=[
 ("linux-release","verified-cargo","d9e141d39b532ff6","aarch64-unknown-linux-musl","repo","ef9389255280ded9"),
 ("windows-release","qualified","1b5238337bcd8d93","x86_64-pc-windows-gnullvm","repo.exe","807454dc00212224"),
]
if "--source=5d38" in sys.argv[1:]:
    source="5d38db57cbdb6cd46aecb31af8f19e03e9f1718f4dcbf30b8efa58d0550d0c90"
    targets=[
        ("linux-release","verified-cargo","5d81bd28b95ef924","aarch64-unknown-linux-musl","repo","c30bcda19b51b8b7"),
        ("windows-release","qualified","fbb7b7a6f44a62e8","x86_64-pc-windows-gnullvm","repo.exe","6866e7f0a887642c"),
    ]
apply="--apply" in sys.argv[1:]
assert set(sys.argv[1:]) <= {"--source=5d38","--apply"}
before=shutil.disk_usage(base).free
rows=[]
for platform,registry,key,target,exe,prefix in targets:
    cache=base/platform/registry/key
    assert cache.resolve(strict=True)==cache and (cache/"CACHEDIR.TAG").is_file()
    receipt=json.loads(cache.with_name(key+".source.json").read_bytes())
    assert receipt["source"]==source and receipt["registryKey"].startswith(key)
    frozen=base/platform/source[:12]/prefix/exe
    assert frozen.resolve(strict=True)==frozen
    digest=sha256(frozen.read_bytes()).hexdigest()
    assert digest.startswith(prefix) and sha256((cache/target/"release"/exe).read_bytes()).hexdigest()==digest
    with ExitStack() as locks:
        profiles=[cache/"release",cache/target/"release"]
        for profile in profiles:
            assert profile.resolve(strict=True)==profile
            for lock in [".cargo-lock",".cargo-build-lock",".cargo-artifact-lock"]:
                path=profile/lock
                fd=locks.enter_context(os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW),"rb"))
                assert stat.S_ISREG(os.fstat(fd.fileno()).st_mode)
                fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        active=subprocess.check_output(["ps","-axo","command="],text=True)
        assert not any(str(cache) in line for line in active.splitlines())
        count=total=0
        for profile in profiles:
            deps=profile/"deps"
            assert deps.resolve(strict=True)==deps
            for library in deps.iterdir():
                if library.suffix not in {".rlib",".rmeta",".o"}:continue
                info=library.lstat()
                if not stat.S_ISREG(info.st_mode) or info.st_nlink!=1:continue
                count+=1
                total+=info.st_blocks*512
                if apply:library.unlink()
        rows.append(dict(key=key,qualified=digest,files=count,allocatedBytes=total))
        assert sha256(frozen.read_bytes()).hexdigest()==digest
print(json.dumps(dict(applied=apply,source=source,subjects=rows,freeBefore=before,freeAfter=shutil.disk_usage(base).free)))
