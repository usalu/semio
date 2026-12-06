from argparse import ArgumentParser
from collections import defaultdict
from datetime import datetime
import json
from pathlib import Path
import shutil
import subprocess


parser = ArgumentParser()
parser.add_argument("current_start", type=datetime.fromisoformat)
parser.add_argument("--apply", action="store_true")
arguments = parser.parse_args()
assert arguments.current_start.tzinfo is not None
current_start = arguments.current_start.timestamp()
scratch = Path("/private/tmp/rx18")
build = scratch / "b/debug/build"
assert scratch.is_mount() and scratch.resolve() == scratch and build.is_dir()
assert (scratch / "b/CACHEDIR.TAG").is_file() and (scratch / "t/CACHEDIR.TAG").is_file()

groups = defaultdict(list)
profile_fields = ("rustc", "features", "target", "profile", "path", "rustflags", "config", "compile_kind")
for manifest in build.glob("*/*/fingerprint/lib-*.json"):
    unit = manifest.parent.parent
    fingerprint = manifest.with_suffix("")
    archives = list((unit / "out").glob("*.rlib"))
    if len(archives) != 1 or not fingerprint.is_file():
        continue
    archive = archives[0]
    if archive.is_symlink() or not archive.name.endswith(f"-{unit.name}.rlib"):
        continue
    record = json.loads(manifest.read_text())
    identity = unit.parent.name, tuple(json.dumps(record[field], sort_keys=True) for field in profile_fields)
    groups[identity].append((manifest.stat().st_mtime, archive, fingerprint))

superseded = []
for versions in groups.values():
    if any(written >= current_start for written, _, _ in versions):
        superseded.extend((archive, fingerprint) for written, archive, fingerprint in versions if written < current_start)
bytes_reclaimed = sum(archive.stat().st_blocks * 512 for archive, _ in superseded)
print(f"{len(superseded)} superseded archives ({bytes_reclaimed / 2**30:.2f} GiB)")

if arguments.apply:
    processes = subprocess.run(["/bin/ps", "-axww", "-o", "command="], check=True, text=True, capture_output=True).stdout
    assert not any(line.startswith(("/Users", "/private")) and str(build) in line and "rustc " in line for line in processes.splitlines()), "a compiler still uses this scratch build"
    for archive, fingerprint in superseded:
        fingerprint.unlink()
        archive.unlink()
    print(f"Scratch free after reclaim {shutil.disk_usage(scratch).free / 2**30:.2f} GiB")
