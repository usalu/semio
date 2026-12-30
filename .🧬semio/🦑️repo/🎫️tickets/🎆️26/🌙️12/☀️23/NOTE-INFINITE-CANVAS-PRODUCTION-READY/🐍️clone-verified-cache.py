"""🗃️ Clones previously verified equal files between two idle Cargo recovery copies."""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import uuid


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def matches(info, recorded):
    device, inode, size, modified, mode, links, blocks = recorded
    return (
        stat.S_ISREG(info.st_mode)
        and (info.st_dev, info.st_ino, info.st_size, info.st_mode, info.st_nlink, info.st_blocks)
        == (device, inode, size, mode, links, blocks)
        and abs(info.st_mtime_ns / 1_000_000 - modified) < 0.001
    )


def main(manifest):
    source_dir = manifest.resolve().parent
    data = json.loads(manifest.read_text())
    source = Path(data["src"])
    destination = Path(data["dest"])
    if source.name != "pdf-lane-keep" or destination.name != "note-lane-keep" or source.parent != destination.parent:
        raise ValueError("unexpected recovery directories")
    if len({source.stat().st_dev, destination.stat().st_dev, source_dir.stat().st_dev}) != 1:
        raise ValueError("recovery directories and temporary output must share a volume")

    opened = subprocess.run(
        ["/usr/sbin/lsof", "-Fn", "-u", str(source.owner())],
        capture_output=True, text=True, timeout=14, check=False,
    )
    if opened.returncode not in (0, 1) or any(
        name.startswith((f"n{source}/", f"n{destination}/")) for name in opened.stdout.splitlines()
    ):
        raise RuntimeError("could not establish idle recovery directories")

    clonefile = ctypes.CDLL(None, use_errno=True).clonefile
    clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
    clonefile.restype = ctypes.c_int
    before = os.statvfs(destination)
    count = 0
    for row in data["rows"]:
        original_path = source / row["rel"]
        duplicate_path = destination / row["rel"]
        if (
            original_path.resolve() != original_path or not original_path.is_relative_to(source)
            or duplicate_path.resolve() != duplicate_path or not duplicate_path.is_relative_to(destination)
        ):
            raise ValueError("recovery path changed")
        original = original_path.lstat()
        duplicate = duplicate_path.lstat()
        if (
            not matches(original, row["source"]) or not matches(duplicate, row["target"])
            or original.st_uid != duplicate.st_uid or original.st_gid != duplicate.st_gid
            or digest(duplicate_path) != row["sha"]
        ):
            raise ValueError("recovery file changed after verification")
        temporary = source_dir / f"clone-{uuid.uuid4()}"
        try:
            if clonefile(os.fsencode(original_path), os.fsencode(temporary), 0):
                number = ctypes.get_errno()
                raise OSError(number, os.strerror(number))
            if digest(temporary) != row["sha"]:
                raise ValueError("cloned file does not match the recorded digest")
            os.chmod(temporary, stat.S_IMODE(duplicate.st_mode))
            os.utime(temporary, ns=(duplicate.st_atime_ns, duplicate.st_mtime_ns))
            if (
                not matches(duplicate_path.lstat(), row["target"])
                or not matches(original_path.lstat(), row["source"])
            ):
                raise ValueError("recovery file changed during cloning")
            os.replace(temporary, duplicate_path)
            count += 1
        finally:
            temporary.unlink(missing_ok=True)
    after = os.statvfs(destination)
    print(f"Verified clones {count}, MiB recovered {(after.f_bavail - before.f_bavail) * after.f_frsize / 2**20:.1f}")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
