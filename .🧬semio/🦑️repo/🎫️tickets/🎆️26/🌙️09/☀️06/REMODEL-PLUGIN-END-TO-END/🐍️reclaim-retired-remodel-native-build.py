"""🧹 Reclaims one observed retired Cargo build-script tree without touching target products."""

from contextlib import ExitStack
from pathlib import Path
import fcntl
import os
import shutil
import stat
import subprocess
import sys
import time

arguments = sys.argv[1:]
host_build_scripts = arguments[:1] == ["--host-build-scripts"]
if host_build_scripts:
    arguments = arguments[1:]

root = Path.home() / ".rb/t/native"
artifact = root / ("b/release/build" if host_build_scripts else "b/wasm32-wasip2/release/build")
minimum_allocated = (512 if host_build_scripts else 2048) * 1024**2
locks = (
    "b/release/.cargo-build-lock",
    "b/wasm32-wasip2/release/.cargo-build-lock",
    "t/wasm32-wasip2/release/.cargo-lock",
    "t/wasm32-wasip2/release/.cargo-artifact-lock",
)
if arguments not in ([], ["--apply"]):
    raise ValueError("Expected optional --host-build-scripts followed by optional --apply")
if not artifact.is_dir() or artifact.resolve() != artifact:
    raise RuntimeError("The exact retired generated build directory is unavailable")

with ExitStack() as held:
    for name in locks:
        path = root / name
        if path.resolve() != path or not path.is_file():
            raise RuntimeError("Expected Cargo lock owner is unavailable")
        lock = held.enter_context(path.open("rb"))
        fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    open_files = subprocess.run(
        ["lsof", "-n", "-P", "+D", str(artifact)], capture_output=True, timeout=30
    )
    if open_files.returncode != 1 or open_files.stdout or open_files.stderr:
        raise RuntimeError("Could not establish that the generated build tree is unused")
    allocated = 0
    newest = 0
    for folder, directories, names in os.walk(artifact, followlinks=False):
        for name in directories + names:
            row = (Path(folder) / name).lstat()
            newest = max(newest, row.st_mtime)
            if stat.S_ISREG(row.st_mode) and row.st_nlink == 1:
                allocated += row.st_blocks * 512
    if time.time() - newest < 12 * 60 * 60 or allocated < minimum_allocated:
        raise RuntimeError("The generated build tree no longer matches the retired observation")
    baseline = shutil.disk_usage(artifact).free
    print(f"Retired build scripts {allocated} allocated bytes; free before {baseline}", flush=True)
    if arguments:
        shutil.rmtree(artifact)
        print(f"Free after {shutil.disk_usage(artifact.parent).free}")
