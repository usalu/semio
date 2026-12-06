"""🗜️ Share blocks between the ticket's two identical preserved base capsules."""
import ctypes
import fcntl
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(__file__).parent / "🗑️generated"
digest = "3003000ac597e8d23274d62a7f841b7d8412658bbdaa5a471980946393d31f8b"
source = root / "devcontainer-base/rootfs.cpio.gz"
archive = root / "linux-guest/archive" / digest
apply = sys.argv[1:] == ["--apply"]


def inspect(path):
    """🔏️ Measure physical bytes, metadata, attributes, and contents."""
    with path.open("rb") as stream:
        file = os.fstat(stream.fileno())
        assert stat.S_ISREG(file.st_mode) and file.st_uid == os.getuid() and not file.st_flags and file.st_nlink == 1
        assert hashlib.file_digest(stream, "sha256").hexdigest() == digest
        attributes = subprocess.run(["/usr/bin/xattr", "-lx", str(path)], check=True, capture_output=True).stdout
        return file, attributes


def idle(path):
    """🪪️ Require no current open descriptor for the selected pathname."""
    observed = subprocess.run(["/usr/sbin/lsof", "-Fn", "--", str(path)], capture_output=True, timeout=10)
    assert observed.returncode == 1 and not observed.stdout and not observed.stderr


def facts(path):
    """📐️ Count actually available APFS bytes."""
    observed = os.statvfs(path)
    return observed.f_bavail * observed.f_frsize


assert sys.platform == "darwin" and sys.argv[1:] in ([], ["--apply"])
idle(source)
idle(archive)
directory = os.open(archive.parent, os.O_RDONLY)
try:
    fcntl.flock(directory, fcntl.LOCK_EX | fcntl.LOCK_NB)
    origin, original_attributes = inspect(source)
    previous, archive_attributes = inspect(archive)
    assert origin.st_dev == previous.st_dev and origin.st_ino != previous.st_ino and original_attributes == archive_attributes
    before = facts(root)
    if apply:
        with TemporaryDirectory(prefix="clone-", dir=archive.parent) as stage:
            incoming = Path(stage) / "capsule"
            clone = ctypes.CDLL(None, use_errno=True).clonefile
            clone.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
            clone.restype = ctypes.c_int
            if clone(os.fsencode(source), os.fsencode(incoming), 1):
                error = ctypes.get_errno()
                raise OSError(error, os.strerror(error))
            incoming.chmod(stat.S_IMODE(previous.st_mode))
            os.utime(incoming, ns=(previous.st_atime_ns, previous.st_mtime_ns))
            candidate, attributes = inspect(incoming)
            assert attributes == archive_attributes and candidate.st_uid == previous.st_uid and candidate.st_gid == previous.st_gid
            assert stat.S_IMODE(candidate.st_mode) == stat.S_IMODE(previous.st_mode) and candidate.st_mtime_ns == previous.st_mtime_ns
            assert source.stat().st_ino == origin.st_ino and source.stat().st_mtime_ns == origin.st_mtime_ns
            assert archive.stat().st_ino == previous.st_ino and archive.stat().st_mtime_ns == previous.st_mtime_ns
            idle(source)
            idle(archive)
            incoming.replace(archive)
            os.fsync(directory)
            assert inspect(archive)[0].st_ino == candidate.st_ino
    after = facts(root)
finally:
    os.close(directory)
print(json.dumps({"applied": apply, "sha256": digest, "size": previous.st_size, "priorAllocatedBytes": previous.st_blocks * 512,
    "availableBefore": before, "availableAfter": after, "difference": after - before}))
