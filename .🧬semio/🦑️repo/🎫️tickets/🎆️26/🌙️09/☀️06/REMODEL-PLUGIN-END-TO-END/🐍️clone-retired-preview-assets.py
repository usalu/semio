"""💽 CoW-deduplicates checked large files of superseded local Remodel previews."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile

root = Path(__file__).parent.resolve() / "🗑️generated"
protected = [root / "28/c5", root / "28/resume-ui/candidate"]
candidates = sorted(root.glob("candidate-1227-native-*")) + [
    root / "28/resume-progress/candidate", root / "28/resume-examples/candidate",
]
ps = subprocess.run(["ps", "e", "-axo", "pid=,command="], capture_output=True, text=True, timeout=10, check=True)
targets = [path for path in candidates if path.is_dir() and str(path) not in ps.stdout]
before = shutil.disk_usage(root).free

def snapshot(path):
    with path.open("rb") as stream:
        first = os.fstat(stream.fileno())
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(2**20), b""):
            digest.update(block)
        last = os.fstat(stream.fileno())
    fields = lambda value: (value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns)
    if fields(first) != fields(last) or fields(last) != fields(path.stat()):
        raise RuntimeError(f"source changed while reading: {path}")
    return last, digest.hexdigest()

groups = defaultdict(list)
for base in protected + targets:
    for file in base.rglob("*"):
        if not file.is_file() or file.is_symlink() or file.stat().st_size < 4 * 2**20:
            continue
        identity, digest = snapshot(file)
        groups[(identity.st_size, digest)].append((file, identity, base in protected))

replaced, logical = 0, 0
for (size, digest), rows in groups.items():
    source, original, _ = rows[0]
    for target, old, keep in rows[1:]:
        if keep or old.st_dev != original.st_dev or old.st_ino == original.st_ino:
            continue
        with tempfile.TemporaryDirectory(prefix=".cow-", dir=target.parent) as temp:
            clone = Path(temp) / "asset"
            subprocess.run(["/bin/cp", "-c", "-p", str(source), str(clone)], check=True, timeout=10)
            saved, actual = snapshot(clone)
            if actual != digest or saved.st_size != size:
                raise RuntimeError(f"clone differs: {target}")
            now = target.stat()
            if (now.st_ino, now.st_mtime_ns, now.st_size) != (old.st_ino, old.st_mtime_ns, old.st_size):
                raise RuntimeError(f"target changed: {target}")
            clone.chmod(stat.S_IMODE(old.st_mode))
            os.utime(clone, ns=(old.st_atime_ns, old.st_mtime_ns))
            os.replace(clone, target)
            replaced += 1
            logical += size

print(json.dumps({"files": replaced, "logicalBytes": logical, "hostFreeBefore": before,
                  "hostFreeAfter": shutil.disk_usage(root).free, "unmodifiedActive": 2}))
