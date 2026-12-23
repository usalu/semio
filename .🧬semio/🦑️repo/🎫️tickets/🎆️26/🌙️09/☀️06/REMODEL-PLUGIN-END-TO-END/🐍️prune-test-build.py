"""🧹️ Removes superseded crate builds from the ticket's test target folder, keeping the newest three per crate. Run it only under build.lock. Usage: python3 prune-test-build.py <target dir> [minimum age in minutes]"""
import os
import pathlib
import shutil
import sys
import time

root = pathlib.Path(sys.argv[1]) / "debug" / "build"
limit = time.time() - 60 * float(sys.argv[2] if len(sys.argv) > 2 else 90)
freed = removed = 0
for crate in root.iterdir():
    if not crate.is_dir():
        continue
    builds = []
    for build in crate.iterdir():
        stats = [os.lstat(os.path.join(folder, name)) for folder, _, names in os.walk(build) for name in names]
        builds.append((max((max(s.st_mtime, s.st_atime) for s in stats), default=0), sum(s.st_blocks * 512 for s in stats), build))
    for used, size, build in sorted(builds, key=lambda row: row[0], reverse=True)[3:]:
        if used < limit:
            shutil.rmtree(build)
            freed += size
            removed += 1
print(f"removed {removed} superseded builds, {freed / 1e9:.1f} GB")
