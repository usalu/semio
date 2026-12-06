"""🗑️ Retire only closed allocation and scheduler cross-check intermediates."""
from contextlib import ExitStack
from pathlib import Path
import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
import uuid

sys.dont_write_bytecode=True
from cross_target_cache import cache_lock

args=set(sys.argv[1:])
assert args<={"--apply","--check-intermediates"}
apply="--apply" in args
check_intermediates="--check-intermediates" in args

generated=Path(__file__).resolve().parent/"🗑️generated"
target=generated/"directory-quota-cross"
assert target.resolve(strict=True)==target
profiles=[target/"debug",target/"aarch64-unknown-linux-musl/debug"]
proofs={}
for path in profiles[1].joinpath("deps").iterdir():
    if path.name.startswith(("semio_framework_repo_cache_status-","semio_framework_capacity_ledger-")) and path.suffix=="" and path.is_file():
        with path.open("rb") as stream:proofs[path]=hashlib.file_digest(stream,"sha256").hexdigest()
assert proofs and any(p.name.startswith("semio_framework_repo_cache_status-") for p in proofs)

before=shutil.disk_usage(generated).free
removed=[]
with ExitStack() as locks:
    directories=[]
    for profile in profiles:
        for name in (".cargo-artifact-lock",".cargo-build-lock",".cargo-lock"):
            guard=profile/name
            assert stat.S_ISREG(guard.lstat().st_mode) and guard.resolve()==guard
            locks.enter_context(cache_lock(guard))
        root=profile/("deps" if check_intermediates else "incremental")
        assert root.is_dir() and root.resolve()==root
        if check_intermediates:
            running=subprocess.check_output(["/bin/ps","-axo","command="],text=True,timeout=10)
            assert not any(str(target) in command and "rustc " in command for command in running.splitlines()),target
            busy=subprocess.run(["/usr/sbin/lsof","-nP","-a","-p",f"^{os.getpid()}","+D",root],capture_output=True,timeout=45)
            assert busy.returncode==1 and not busy.stdout and not busy.stderr,busy.stderr.decode(errors="replace")
            selected=[]
            for path in sorted(root.iterdir()):
                observed=path.lstat()
                if path.suffix in (".rlib",".rmeta") and stat.S_ISREG(observed.st_mode) and observed.st_nlink==1:
                    selected.append((path,observed.st_blocks*512))
            directories.extend(selected)
            continue
        for crate in root.iterdir():
            assert crate.is_dir() and crate.resolve()==crate
            for lock in crate.glob("*.lock"):
                assert stat.S_ISREG(lock.lstat().st_mode) and lock.resolve()==lock
                locks.enter_context(cache_lock(lock))
            for session in (child for child in crate.iterdir() if child.is_dir()):
                assert session.resolve()==session and session.name.startswith("s-")
                prefix=session.name.rsplit("-",1)[0]
                assert (crate/(prefix+".lock")).is_file(),session
        running=subprocess.check_output(["/bin/ps","-axo","command="],text=True,timeout=10)
        assert not any(str(root) in command and "rustc " in command for command in running.splitlines()),root
        busy=subprocess.run(["/usr/sbin/lsof","-nP","-a","-p",f"^{os.getpid()}","+D",root],capture_output=True,timeout=45)
        assert busy.returncode==1 and not busy.stdout and not busy.stderr,busy.stderr.decode(errors="replace")
        allocated=sum(Path(base,name).lstat().st_blocks*512 for base,_,files in os.walk(root) for name in files)
        directories.append((root,allocated))
    for root,allocated in directories:
        if apply:
            if check_intermediates:
                root.unlink()
            else:
                stage=generated/("retired-quota-incremental-"+uuid.uuid4().hex)
                root.rename(stage)
                shutil.rmtree(stage)
        removed.append({"relativePath":str(root.relative_to(generated)),"allocatedBytes":allocated})
for path,expected in proofs.items():
    with path.open("rb") as stream:assert hashlib.file_digest(stream,"sha256").hexdigest()==expected
print(json.dumps({"applied":apply,"freeBefore":before,"freeAfter":shutil.disk_usage(generated).free,
    "profiles":removed,"preservedExecutables":{str(p.relative_to(generated)):v for p,v in proofs.items()}}))
