import argparse
import fcntl
import hashlib
import json
import os
import shutil
import stat
import subprocess
from datetime import datetime, timedelta, timezone
from pathlib import Path


def allocated_package(package, file_cutoff, directory_cutoff, device):
    allocated = 0
    libraries = 0
    for parent, directories, files in os.walk(package):
        for name in directories + files:
            path = Path(parent, name)
            status = path.lstat()
            cutoff = directory_cutoff if stat.S_ISDIR(status.st_mode) else file_cutoff
            if status.st_dev != device or status.st_mtime >= cutoff or path.is_symlink() or path.suffix == ".wasm":
                return 0
            if stat.S_ISREG(status.st_mode) and status.st_nlink == 1:
                allocated += status.st_blocks * 512
                libraries += path.suffix in {".rlib", ".rmeta"}
    return allocated if libraries else 0


def open_cache_paths(cache):
    result = subprocess.run(
        ["/usr/sbin/lsof", "-nP", "-Fn", "-u", cache.owner()],
        text=True, capture_output=True, timeout=30, check=True,
    )
    return sum(line.startswith("n" + str(cache) + "/") for line in result.stdout.splitlines())


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


parser = argparse.ArgumentParser()
parser.add_argument("--apply", action="store_true")
parser.add_argument("--target", choices=("wasm32-wasip2", "native"), default="wasm32-wasip2")
args = parser.parse_args()
if not __debug__:
    raise SystemExit("Cache retirement requires active verification assertions")
ticket = Path(__file__).resolve().parent
cache = Path.home() / "Library/Caches/semio/state/3f08bbea/b/r/m/note-lane-keep"
live = cache.parent / "u/l/p1a359"
intermediates = cache / ("debug/build" if args.target == "native" else "wasm32-wasip2/debug/build")
binary = cache / "t-ce555540/wasm32-wasip2/debug/semio_hub_note_component.wasm"
expected = "ad9f475843e40916563ff00b3c2082e00402aaf5418ff590552e2466ff577a84"
assert cache.resolve() == cache and intermediates.resolve() == intermediates and not live.exists()
lane = json.loads((cache / "lane.json").read_text())
assert lane["id"] == "p1a359" and lane["flavour"] == "prototype"
assert lane["crates"] == ["semio-hub-note-component"] and digest(binary) == expected
assert open_cache_paths(cache) == 0
file_cutoff = datetime(2026, 12, 26, tzinfo=timezone.utc).timestamp()
directory_cutoff = (datetime.now(timezone.utc) - timedelta(hours=6)).timestamp()
device = intermediates.stat().st_dev
packages = []
for package in intermediates.iterdir():
    if package.is_dir() and not package.is_symlink() and package.name not in {"semio-hub-note-component", "semio-os-store-codec-factory"}:
        allocated = allocated_package(package, file_cutoff, directory_cutoff, device)
        if allocated:
            packages.append((allocated, package))
selected = []
planned = 0
for allocated, package in sorted(packages, reverse=True):
    selected.append((allocated, package))
    planned += allocated
    if planned >= 5 * 2**30:
        break
print(json.dumps({"packages": [p.name for _, p in selected], "allocatedBytes": planned, "freeBytes": shutil.disk_usage(cache).free}), flush=True)
if args.apply:
    restore_lock = ticket.parents[2] / "🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/cargo/lock"
    restore_lock.mkdir()
    pidfile = restore_lock / "pid"
    try:
        pidfile.write_text(str(os.getpid()))
        with (intermediates.parent / ".cargo-build-lock").open("r+b") as compiler_lock:
            fcntl.flock(compiler_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            assert not live.exists() and open_cache_paths(cache) == 1
            assert digest(binary) == expected
            assert all(allocated_package(package, file_cutoff, directory_cutoff, device) == allocated for allocated, package in selected)
            for _, package in selected:
                shutil.rmtree(package)
            assert digest(binary) == expected
            print(json.dumps({"freeBytesAfter": shutil.disk_usage(cache).free, "retainedSha256": expected}))
    finally:
        pidfile.unlink(missing_ok=True)
        restore_lock.rmdir()
