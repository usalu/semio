"""📦 Relocate large finished test archives into a private scratch directory on the temporary fleet volume."""
import hashlib
import os
from pathlib import Path
import shutil
import sys
import tempfile
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
pool = Path(sys.argv[1]).resolve(strict=True)
if pool == generated or shutil.disk_usage(pool).free < 16 << 30:
    raise RuntimeError("Insufficient temporary volume capacity")
marker = generated / "native-test-scratch.path"
if os.environ.get("SEMIO_NATIVE_CACHE_VOLUME") == "1":
    if not pool.is_mount() or (pool/".owner").read_text() != str(generated):
        raise RuntimeError("External compiler volume ownership mismatch")
    scratch = pool/"retained-compiler-products"
    scratch.mkdir(exist_ok=True)
elif marker.exists():
    scratch = Path(marker.read_text().strip())
    if scratch.parent != pool or not (scratch / ".owner").is_file() or (scratch / ".owner").read_text() != str(generated):
        raise RuntimeError("Scratch ownership changed")
else:
    scratch = Path(tempfile.mkdtemp(prefix="procedural3d-native-tests-", dir=pool))
    (scratch / ".owner").write_text(str(generated))
    marker.write_text(str(scratch))
anchor = (generated / "current-generation3d-app-laws-editor-unit.log").stat()
start = getattr(anchor, "st_birthtime", anchor.st_ctime)
lane = sys.argv[2] if len(sys.argv) > 2 else "native-app-laws"
if lane not in {"native-session", "native-app-laws"}:
    raise ValueError("Unknown private compiler lane")
if (generated / lane).is_symlink():
    print("Compiler lane already uses external storage")
    sys.exit(0)
target = generated / lane / "build/prototype/build"
def signature(path):
    s = path.lstat()
    return (s.st_ino, s.st_size, s.st_mtime_ns, s.st_nlink)
def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for data in iter(lambda: f.read(2 << 20), b""):
            h.update(data)
    return h.digest()
freed = 0
files = list(target.glob("*/*/out/*.rlib"))
if os.environ.get("SEMIO_NATIVE_CACHE_VOLUME") == "1":
    files.extend(target.glob("*/*/out/*.rmeta"))
for path in sorted(files, key=lambda p: p.lstat().st_size, reverse=True):
    if freed >= 5 << 30:
        break
    if path.is_symlink():
        continue
    before = signature(path)
    if before[3] != 1 or before[1] < 3 << 20 or not start < before[2] / 1e9 < time.time() - 300:
        continue
    copy = scratch / lane / (str(before[2]) + "-" + path.name)
    copy.parent.mkdir(exist_ok=True)
    temp = path.with_suffix(".relocating")
    if copy.exists() or temp.exists():
        continue
    shutil.copy2(path, copy)
    if digest(copy) != digest(path) or signature(path) != before:
        copy.unlink()
        continue
    temp.symlink_to(copy)
    if signature(path) != before:
        temp.unlink()
        copy.unlink()
        continue
    os.replace(temp, path)
    freed += before[1]
    print(freed, path.name, flush=True)
