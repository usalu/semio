"""🧹 Release superseded ticket build variants while keeping three recent copies per artifact."""
from collections import defaultdict
from contextlib import ExitStack
from pathlib import Path
import fcntl
import re
import shutil
import stat
import subprocess
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
import sys
pressure = '--pressure' in sys.argv
age = time.time() - (900 if pressure else 3600)
keep = 1 if pressure else 3
live = set(subprocess.check_output(["ps", "-axo", "comm="], text=True).splitlines())
for profile in (generated / "entry/debug", generated / "optimized/release"):
    groups = defaultdict(list)
    with ExitStack() as locks:
        try:
            for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
                handle = locks.enter_context((profile / name).open("rb"))
                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print(profile.name, "active compiler owns artifacts", flush=True)
            continue
        dependencies = profile / "deps"
        if not dependencies.exists():
            continue
        if dependencies.resolve() != dependencies or not dependencies.is_dir():
            raise ValueError(dependencies)
        for file in dependencies.iterdir():
            match = re.fullmatch(r"((?:lib)?semio_[a-z0-9_]+|repo)-[a-f0-9]{16}(\.rlib|\.rmeta|)", file.name)
            if match:
                groups[match.groups()].append((file.lstat().st_mtime, file))
        freed = 0
        for variants in groups.values():
            for modified, file in sorted(variants, reverse=True)[keep:]:
                info = file.lstat()
                if modified < age and info.st_nlink == 1 and stat.S_ISREG(info.st_mode) and str(file) not in live:
                    file.unlink()
                    freed += info.st_blocks * 512
        print(profile.name, freed // 2**20, "MiB retired", flush=True)
print("remaining MiB", shutil.disk_usage(generated).free // 2**20)
