"""🧹 Remove old standalone Rust codegen scratch objects from the idle ticket-local compiler."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import json
import re
import shutil
import stat
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
profile = generated / "entry/debug"
deps = profile / "deps"
assert deps.resolve() == deps and deps.is_dir()
pattern = re.compile(r"(?:semio_[a-z0-9_]+|repo)-[a-f0-9]{16}\..+\.rcgu\.o")
cutoff = time.time() - 6 * 3600
count = allocated = 0
with ExitStack() as locks:
    for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
        stream = locks.enter_context((profile/name).open("rb"))
        fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
    for path in deps.glob("*.rcgu.o"):
        if not pattern.fullmatch(path.name):
            continue
        row = path.lstat()
        if stat.S_ISREG(row.st_mode) and row.st_nlink == 1 and row.st_mtime < cutoff:
            path.unlink()
            count += 1
            allocated += row.st_blocks * 512
print(json.dumps({"removed":count,"allocatedBytes":allocated,"availableBytes":shutil.disk_usage(generated).free}))
