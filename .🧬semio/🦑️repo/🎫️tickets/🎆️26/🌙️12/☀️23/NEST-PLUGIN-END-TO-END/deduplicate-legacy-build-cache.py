"""Replace identical files in the old Nest build mirror with APFS clones.

Keep the mirror's original names, modes, and timestamps. Do not touch the live source,
nonidentical files, active mirror processes, or files with special metadata.
"""

from ctypes import CDLL, c_char_p, c_int, get_errno
from hashlib import sha256
import json
import os
from pathlib import Path
from shutil import disk_usage
import stat
from subprocess import run
from tempfile import TemporaryDirectory

workspace = Path.cwd()
mirror = Path.home() / ".rb" / "nest"
prefix = Path("🎓️teaching/🏛️architecture/🧍️staffage")
scope = mirror / prefix
manifest = json.loads((mirror / ".playground-copy.json").read_text())
open_cwds = run(["lsof", "-b", "-d", "cwd", "-Fn"], capture_output=True, text=True, timeout=30)
if any(line.startswith("n" + str(mirror)) for line in open_cwds.stdout.splitlines()):
    raise SystemExit("The old Nest workspace is in use.")

def digest(path):
    value = sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024**2), b""):
            value.update(chunk)
    return value.digest()

def metadata(info):
    return info.st_dev, info.st_uid, info.st_gid, info.st_mode, info.st_flags

def safe_kind(path, info):
    return stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and not path.is_symlink() and path.resolve() == path

candidates = []
for item in scope.rglob("*"):
    info = item.lstat()
    relative = item.relative_to(mirror)
    if info.st_size >= 2 * 1024**2 and relative.as_posix() in manifest and safe_kind(item, info):
        candidates.append((info.st_size, item, relative))
candidates.sort(reverse=True)

clone = CDLL(None, use_errno=True).clonefile
clone.argtypes = [c_char_p, c_char_p, c_int]
clone.restype = c_int
attributes = Path(__file__).parent / "🗑️generated"
attributes.mkdir(exist_ok=True)
baseline = disk_usage(workspace).free
total = 0
count = 0
try:
    with TemporaryDirectory(dir=attributes) as directory:
        stage = Path(directory).resolve() / "asset"
        for _, mirror_file, relative in candidates:
            source = workspace / relative
            if not source.exists():
                continue
            original, candidate = mirror_file.lstat(), source.lstat()
            if not safe_kind(source, candidate) or metadata(original) != metadata(candidate) or original.st_size != candidate.st_size:
                continue
            listing = run(["ls", "-lde", str(mirror_file), str(source)], capture_output=True, text=True, check=True)
            if len(listing.stdout.splitlines()) != 2 or digest(mirror_file) != digest(source):
                continue
            try:
                if clone(os.fsencode(source), os.fsencode(stage), 0):
                    raise OSError(get_errno(), "APFS clone failed", str(source))
                if metadata(stage.lstat()) != metadata(original) or digest(stage) != digest(mirror_file) or mirror_file.lstat() != original:
                    continue
                mirror_attrs = run(["xattr", "-lx", str(mirror_file)], capture_output=True, check=True).stdout
                stage_attrs = run(["xattr", "-lx", str(stage)], capture_output=True, check=True).stdout
                if mirror_attrs != stage_attrs or mirror_file.lstat() != original:
                    continue
                os.utime(stage, ns=(original.st_atime_ns, original.st_mtime_ns))
                os.replace(stage, mirror_file)
                total += original.st_blocks * 512
                count += 1
            finally:
                stage.unlink(missing_ok=True)
finally:
    if not any(attributes.iterdir()):
        attributes.rmdir()
print(f"Verified APFS clones: {count}; original block estimates: {total}; observed free before: {baseline}; after: {disk_usage(workspace).free}")
