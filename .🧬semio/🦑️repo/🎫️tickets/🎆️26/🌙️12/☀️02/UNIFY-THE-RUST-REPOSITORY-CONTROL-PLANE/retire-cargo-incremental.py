"""🧹 Retire this ticket's idle Rust incremental caches while preserving every deliverable."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import os
import shutil
import stat
import uuid

generated = Path(__file__).resolve().parent/"🗑️generated"
profiles = [generated/"entry/debug",generated/"linux-guest/build/debug",
            generated/"linux-guest/build/aarch64-unknown-linux-musl/debug",
            generated/"linux-guest/build/x86_64-pc-windows-gnullvm/debug"]
for target in ("x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu"):
    directory=generated/f"cross-{target}"
    profiles.extend([directory/"debug",directory/target/"debug"])
retired=[]
with ExitStack() as stack:
    for profile in profiles:
        if profile.resolve()!=profile or not profile.is_dir():raise ValueError(profile)
        lock=stack.enter_context((profile/".cargo-lock").open("rb"))
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
    for profile in profiles:
        cache=profile/"incremental"
        if not cache.exists():continue
        if not stat.S_ISDIR(cache.lstat().st_mode) or os.path.ismount(cache):raise ValueError(cache)
        old=generated/("retired-inc-"+uuid.uuid4().hex)
        cache.rename(old)
        retired.append(old)
        print("retired",profile.relative_to(generated),flush=True)
for old in retired:shutil.rmtree(old)
print("free MiB",shutil.disk_usage(generated).free//2**20)
