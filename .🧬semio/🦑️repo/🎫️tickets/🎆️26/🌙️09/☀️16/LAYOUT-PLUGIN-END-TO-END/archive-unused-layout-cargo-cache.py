import argparse
from contextlib import ExitStack
import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import tarfile
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("--apply", action="store_true")
parser.add_argument("--phase", choices=("outside-held-lock", "retry-inputs"), default="outside-held-lock")
args = parser.parse_args()
image = Path("/Users/ueli/.l/3f08/x/p-16c1dec9/m")
home = image / "cargo/home"
registry = home / "registry"
lane = image / "u/l/p731989"
cut = Path("/Users/ueli/.l/3f08/c/25d89eee9f22")
lockfile = cut / ".cache/w/d125d037a6/🌎️hub/Cargo.lock"
ticket = Path(__file__).resolve().parent
output = ticket / f"🗑️generated/layout-cargo-cache-{args.phase}.tar.gz"
MiB = 2 ** 20
required_bytes = 4096 * MiB


def physical_directory(path, device):
    row = path.lstat()
    if not stat.S_ISDIR(row.st_mode) or row.st_dev != device:
        raise RuntimeError(f"Unexpected directory owner for {path}")
    return row


def file_stat(path, device):
    row = path.lstat()
    if not stat.S_ISREG(row.st_mode) or row.st_dev != device or row.st_nlink != 1:
        raise RuntimeError(f"Unexpected file owner for {path}")
    return row


def identity(row):
    return row.st_dev, row.st_ino, row.st_size, row.st_mtime_ns


def physical_free(path):
    row = os.statvfs(path)
    return row.f_bavail * row.f_frsize


def read_selection():
    with lockfile.open("rb") as stream:
        packages = tomllib.load(stream)["package"]
    return {
        f'{row["name"]}-{row["version"]}'
        for row in packages
        if row.get("source", "").startswith("registry+")
    }


def package_files(package, device):
    files = []
    for directory, children, names in os.walk(package):
        for child in children:
            physical_directory(Path(directory) / child, device)
        for name in names:
            path = Path(directory) / name
            files.append((path, file_stat(path, device)))
    return files


def candidates(selected, device):
    rows = []
    for index in sorted((registry / "src").iterdir()):
        physical_directory(index, device)
        archives = registry / "cache" / index.name
        physical_directory(archives, device)
        for package in sorted(index.iterdir()):
            archive = archives / f"{package.name}.crate"
            if package.name in selected or not archive.is_file():
                continue
            try:
                root_stat = physical_directory(package, device)
                files = package_files(package, device)
                if files:
                    rows.append((package, root_stat, [*files, (archive, file_stat(archive, device))]))
            except RuntimeError:
                continue
    return rows


def file_digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


device = image.lstat().st_dev
physical_directory(home, device)
physical_directory(registry, device)
physical_directory(lane, device)
if output.parent.stat().st_dev == device or image.parent.stat().st_dev == device:
    raise SystemExit("Expected the compiler image and the backup destination on separate filesystems")
if json.loads((lane / "semio-snapshot-root.json").read_text())["root"] != str(cut):
    raise SystemExit("The retained compiler lane and source cut differ")
selected = read_selection()
if len(selected) != 548:
    raise SystemExit("The held Layout lockfile package inventory changed")

with ExitStack() as locks:
    for name in (".package-cache-mutate", ".package-cache"):
        path = home / name
        expected = file_stat(path, device)
        stream = locks.enter_context(path.open("r+b"))
        fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if identity(os.fstat(stream.fileno())) != identity(expected) or identity(path.lstat()) != identity(expected):
            raise SystemExit(f"Cargo registry lock owner changed for {name}")
    before = physical_free(image)
    rows = candidates(selected, device)
    bytes_to_reclaim = sum(row.st_blocks * 512 for _, _, files in rows for _, row in files)
    print(json.dumps({"freeBytes": before, "requiredBytes": required_bytes,
                      "packages": len(rows), "physicalBytes": bytes_to_reclaim}), flush=True)
    if not args.apply or before >= required_bytes:
        raise SystemExit(0)
    inventory = {}
    with tarfile.open(output, "x:gz", compresslevel=1) as backup:
        for _, _, files in rows:
            for path, row in files:
                name = path.relative_to(home).as_posix()
                if name in inventory or identity(path.lstat()) != identity(row):
                    raise SystemExit(f"Cargo cache entry changed while planning: {name}")
                inventory[name] = file_digest(path)
                backup.add(path, arcname=name, recursive=False)
    with tarfile.open(output, "r:gz") as backup:
        for entry in backup:
            if not entry.isfile():
                raise SystemExit(f"Unexpected archive record: {entry.name}")
            with backup.extractfile(entry) as stream:
                received = hashlib.file_digest(stream, "sha256").hexdigest()
            if inventory.pop(entry.name, None) != received:
                raise SystemExit(f"Archive verification failed: {entry.name}")
    if inventory:
        raise SystemExit("Archive inventory incomplete")
    if read_selection() != selected:
        raise SystemExit("The selected Cargo inputs changed while the archive was verified")
    for package, root_stat, files in rows:
        if identity(package.lstat()) != identity(root_stat) or any(
            identity(path.lstat()) != identity(row) for path, row in files
        ):
            raise SystemExit("Cargo cache changed after the verified archive was written")
    for package, _, files in rows:
        shutil.rmtree(package)
        files[-1][0].unlink()
        if physical_free(image) >= required_bytes + 32 * MiB:
            break
    after = physical_free(image)
    print(json.dumps({"freeBytes": after, "recoveredBytes": after - before,
                      "backup": output.name, "backupSha256": file_digest(output)}), flush=True)
