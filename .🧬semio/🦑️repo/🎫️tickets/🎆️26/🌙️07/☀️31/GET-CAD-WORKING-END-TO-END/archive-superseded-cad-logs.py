import gzip
import hashlib
import os
from pathlib import Path
import shutil
import stat
import subprocess
import time

DIRECTORY = Path(__file__).parent / "🗑️generated"
NAMES = ("cad-obj-frozen-component-build-after-disk-recovery.log", "link-flow-after-retained-diff.log")

def identity(path):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise ValueError(f"Expected a regular single-link file: {path}")
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns

def require_inactive(path):
    if time.time() - path.stat().st_mtime < 8 * 3600:
        raise ValueError(f"Recent artifact: {path}")
    observed = subprocess.run(["/usr/sbin/lsof", "-nP", "-w", "--", str(path)], capture_output=True, timeout=15)
    if observed.returncode != 1 or observed.stdout or observed.stderr:
        raise ValueError(f"Could not prove an inactive artifact: {path}")

def archive(path):
    require_inactive(path)
    original = identity(path)
    target = path.with_suffix(path.suffix + ".gz")
    temporary = path.with_suffix(path.suffix + ".archiving.gz")
    if target.exists() or target.is_symlink():
        raise FileExistsError(target)
    with temporary.open("xb") as output:
        try:
            with path.open("rb") as source, gzip.GzipFile(fileobj=output, mode="wb", compresslevel=3, mtime=0) as compressed:
                shutil.copyfileobj(source, compressed)
        except BaseException:
            temporary.unlink()
            raise
    try:
        with path.open("rb") as source, gzip.open(temporary, "rb") as recovered:
            expected = hashlib.file_digest(source, "sha256").hexdigest()
            actual = hashlib.file_digest(recovered, "sha256").hexdigest()
        require_inactive(path)
        if actual != expected or identity(path) != original:
            raise ValueError(f"Artifact changed during archiving: {path}")
        os.link(temporary, target)
        path.unlink()
        print(f"{target.name} recovered {original[2] - target.stat().st_size} bytes, original SHA-256 {actual}")
    finally:
        temporary.unlink()

for name in NAMES:
    archive(DIRECTORY / name)
