import argparse
from contextlib import ExitStack
import fcntl
import hashlib
import json
import os
from pathlib import Path
import stat
import tarfile
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("--hub", action="store_true")
args = parser.parse_args()
cut = Path("/Users/ueli/.l/3f08/c/25d89eee9f22")
image = Path("/Users/ueli/.l/3f08/x/p-16c1dec9/m")
home = image / "cargo/home"
lane = image / "u/l/p731989"
archive = Path(__file__).resolve().parent / "🗑️generated/layout-cargo-cache-outside-held-lock.tar.gz"
digest = "3339fe9851d65604d32a2652e766b2029b617131235c4652e2bad669f4d800bd"

with archive.open("rb") as stream:
    if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
        raise SystemExit("The verified registry archive changed")
if json.loads((lane / "semio-snapshot-root.json").read_text())["root"] != str(cut):
    raise SystemExit("The retained compiler lane and source cut differ")

locks = [cut / "Cargo.lock"]
if args.hub:
    locks.append(cut / "🌎️hub/Cargo.lock")
needed = {}
for lock in locks:
    with lock.open("rb") as stream:
        for package in tomllib.load(stream)["package"]:
            if package.get("source", "").startswith("registry+"):
                name = f'{package["name"]}-{package["version"]}.crate'
                checksum = package["checksum"]
                if needed.setdefault(name, checksum) != checksum:
                    raise SystemExit(f"Conflicting Cargo checksums for {name}")

device = image.lstat().st_dev
written = []
with ExitStack() as held:
    for name in (".package-cache-mutate", ".package-cache"):
        path = home / name
        before = path.lstat()
        if not stat.S_ISREG(before.st_mode) or before.st_dev != device or before.st_nlink != 1:
            raise SystemExit(f"Unexpected Cargo lock owner for {name}")
        stream = held.enter_context(path.open("r+b"))
        fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if os.fstat(stream.fileno()).st_ino != before.st_ino or path.lstat().st_ino != before.st_ino:
            raise SystemExit(f"Cargo lock owner changed for {name}")
    with tarfile.open(archive, "r:gz") as backup:
        for entry in backup:
            relative = Path(entry.name)
            if len(relative.parts) != 4 or relative.parts[:2] != ("registry", "cache") or relative.name not in needed:
                continue
            if not entry.isfile() or ".." in relative.parts:
                raise SystemExit(f"Invalid registry archive entry: {entry.name}")
            destination = home / relative
            parent = destination.parent
            if parent.resolve() != parent or parent.lstat().st_dev != device:
                raise SystemExit(f"Unexpected registry cache owner for {parent}")
            if destination.exists():
                continue
            with backup.extractfile(entry) as stream:
                data = stream.read()
            if hashlib.sha256(data).hexdigest() != needed[relative.name]:
                raise SystemExit(f"Cargo lock checksum mismatch for {relative.name}")
            temporary = destination.with_suffix(".semio-recover")
            with temporary.open("xb") as stream:
                try:
                    stream.write(data)
                    stream.flush()
                    os.fsync(stream.fileno())
                    os.link(temporary, destination)
                    written.append(relative.name)
                finally:
                    temporary.unlink()
    available = {path.name for path in (home / "registry/cache").glob("*/*.crate")}
    missing = sorted(needed.keys() - available)
    if missing:
        raise SystemExit(f"Cargo planning inputs remain absent: {missing}")
    space = os.statvfs(image)
    print(json.dumps({"restored": len(written), "verifiedLockedArchives": len(needed),
                      "freeBytes": space.f_bavail * space.f_frsize}))
