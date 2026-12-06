"""🧹 Retire unused libraries from the accepted historical dashboard check."""
from contextlib import ExitStack
from hashlib import file_digest
from pathlib import Path
import fcntl
import json
import os
import shutil
import stat
import subprocess

generated = Path(__file__).resolve().parent / "🗑️generated"
profile = generated / "dashboard-exact-src/sealed/5aaddb279f60/debug"
dependencies = profile / "deps"
frozen = generated / "cs/dashboard-5aadd-40e5bc9fe677/semio"
expected = "40e5bc9fe67741ca1046468a178e08d97f1318955292d7ef415c00cc73559a0f"

def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

with ExitStack() as locks:
    assert dependencies.is_dir() and dependencies.resolve(strict=True) == dependencies
    for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
        path = profile / name
        before = path.lstat()
        held = locks.enter_context(os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb"))
        after = os.fstat(held.fileno())
        assert stat.S_ISREG(before.st_mode) and before.st_dev == after.st_dev and before.st_ino == after.st_ino
        fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
    observed = subprocess.run(["/usr/sbin/lsof", "-b", "-nP", "-Fpn"], check=True, capture_output=True, text=True, timeout=30)
    pid = None
    for line in observed.stdout.splitlines():
        if line.startswith("p"):
            pid = int(line[1:])
        if line == "n"+str(profile) or line.startswith("n"+str(profile)+"/"):
            assert pid == os.getpid(), "An active process is using the dashboard target"
    assert digest(profile/"semio") == digest(frozen) == expected
    candidates = []
    for path in sorted(dependencies.iterdir()):
        if path.suffix not in (".rlib", ".rmeta"):
            continue
        physical = path.lstat()
        assert stat.S_ISREG(physical.st_mode) and physical.st_nlink == 1
        candidates.append((path, physical))
    before = shutil.disk_usage(profile).free
    for path, physical in candidates:
        actual = path.lstat()
        assert (actual.st_dev, actual.st_ino, actual.st_size, actual.st_mtime_ns) == (physical.st_dev, physical.st_ino, physical.st_size, physical.st_mtime_ns)
        path.unlink()
    after = shutil.disk_usage(profile).free
    assert digest(profile/"semio") == digest(frozen) == expected
print(json.dumps({"profile": str(profile), "preservedSha256": expected,
                  "retired": [path.name for path, _ in candidates],
                  "allocatedBytes": sum(physical.st_blocks * 512 for _, physical in candidates),
                  "freeBefore": before, "freeAfter": after, "freeDelta": after-before}, indent=2))
