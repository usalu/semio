"""🧹 Inspect or retire idle debug compiler sessions from this ticket's entry cache."""

from contextlib import ExitStack
from pathlib import Path
import argparse
import fcntl
import os
import shutil
import stat
import time
import uuid


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
generated = Path(__file__).resolve().parent / "🗑️generated"
entry = generated / "entry"
profiles = [
    entry / "debug",
    *(entry / target / "debug" for target in (
        "aarch64-unknown-linux-musl",
        "x86_64-pc-windows-gnu",
        "x86_64-unknown-linux-gnu",
    )),
]
cutoff = time.time() - 90 * 60
before = shutil.disk_usage(entry).free
retired = []
size = 0

with ExitStack() as locks:
    for profile in profiles:
        if profile.resolve() != profile or not profile.is_dir():
            raise ValueError(profile)
        for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
            guard = profile / name
            if name == ".cargo-artifact-lock" and not guard.exists():
                continue
            guard_stat = guard.lstat()
            if not stat.S_ISREG(guard_stat.st_mode):
                raise ValueError(guard)
            lock = locks.enter_context(os.fdopen(os.open(guard, os.O_RDONLY | os.O_NOFOLLOW), "rb"))
            held = os.fstat(lock.fileno())
            if (held.st_dev, held.st_ino) != (guard_stat.st_dev, guard_stat.st_ino):
                raise ValueError(guard)
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    for profile in profiles:
        cache = profile / "incremental"
        if not cache.exists():
            continue
        if cache.resolve() != cache or not cache.is_dir() or os.path.ismount(cache):
            raise ValueError(cache)
        alloc = count = 0
        for crate in cache.iterdir():
            if crate.is_symlink() or not crate.is_dir() or os.path.ismount(crate):
                continue
            for session in crate.glob("s-*"):
                if session.is_symlink() or not session.is_dir() or os.path.ismount(session):
                    continue
                rows = [path.lstat() for path in [session, *session.rglob("*")]]
                if any(row.st_mtime >= cutoff or row.st_dev != held.st_dev for row in rows):
                    continue
                allocated = 512 * sum(row.st_blocks for row in rows)
                count += 1
                alloc += allocated
                if args.apply:
                    retirement = generated / ("retired-inc-" + uuid.uuid4().hex)
                    session.rename(retirement)
                    retired.append(retirement)
        size += alloc
        print(f"{profile.relative_to(entry)} eligible_sessions={count} allocated_bytes={alloc}", flush=True)

for retirement in retired:
    shutil.rmtree(retirement)

after = shutil.disk_usage(entry).free
print(f"removed_sessions={len(retired)} eligible_allocated_bytes={size} free_before={before} free_after={after} free_delta={after-before}")
