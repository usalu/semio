"""🧹 Retire the unused WASI build intermediates of the prior private Remodel lane."""
import fcntl
import json
import shutil
import stat
import subprocess
import time
from contextlib import ExitStack
from pathlib import Path


lane = Path.home() / ".rb" / "t" / "native"
build_profile = lane / "b" / "wasm32-wasip2" / "release"
artifact_profile = lane / "t" / "wasm32-wasip2" / "release"
intermediates = build_profile / "build"
lock_paths = (
    build_profile / ".cargo-build-lock",
    artifact_profile / ".cargo-lock",
    artifact_profile / ".cargo-artifact-lock",
)

if intermediates.resolve(strict=True) != intermediates or not intermediates.is_dir():
    raise SystemExit("The exact private WASI build-intermediate directory is unavailable")

with ExitStack() as stack:
    for path in lock_paths:
        if path.resolve(strict=True) != path:
            raise SystemExit(f"The expected Cargo lock is redirected: {path}")
        lock = stack.enter_context(path.open("r+b"))
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    opened = subprocess.run(
        ["/usr/sbin/lsof", "-nP", "+D", str(intermediates)],
        capture_output=True, text=True, timeout=20, check=False,
    )
    if opened.returncode != 1 or opened.stdout.strip() or opened.stderr.strip():
        raise SystemExit("The old private build intermediates are open or cannot be verified")

    oldest_live_write = time.time() - 2 * 60 * 60
    allocated = 0
    files = 0
    for entry in intermediates.rglob("*"):
        info = entry.lstat()
        if info.st_mtime > oldest_live_write:
            raise SystemExit(f"The private build intermediates were used too recently: {entry}")
        if stat.S_ISREG(info.st_mode):
            allocated += info.st_blocks * 512
            files += 1
    before = shutil.disk_usage(intermediates).free
    shutil.rmtree(intermediates)
    after = shutil.disk_usage(build_profile).free

print(json.dumps({
    "filesRetired": files,
    "allocatedBytes": allocated,
    "freeBefore": before,
    "freeAfter": after,
    "reclaimedBytes": after - before,
}, indent=2))
