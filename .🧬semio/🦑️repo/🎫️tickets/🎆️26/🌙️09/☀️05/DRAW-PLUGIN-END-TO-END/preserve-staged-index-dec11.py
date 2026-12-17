"""🔒 Preserve the current staged index and its modified blobs without locking Git."""

from hashlib import file_digest, new, sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import json
import os
import subprocess
import sys


def git(*args, input=None):
    return subprocess.run(["git", *args], input=input, env=environment, check=True,
                          capture_output=True).stdout


def identity(path):
    stamp = path.stat()
    return stamp.st_dev, stamp.st_ino, stamp.st_size, stamp.st_mtime_ns


environment = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
destination = Path(sys.argv[1])
root = Path.cwd().resolve()
index = Path(os.fsdecode(git("rev-parse", "--git-path", "index").rstrip())).resolve()
if index != root / ".git" / "index":
    raise ValueError(f"Unexpected Git index path: {index}")
stamp = identity(index)
head = git("rev-parse", "HEAD").decode().strip()
algorithm = git("rev-parse", "--show-object-format").decode().strip()
arguments = ("diff-index", "--cached", "--raw", "-z", "--no-renames", "--no-abbrev", head)
raw = git(*arguments)
parts = raw.split(b"\0")
assert parts.pop() == b"" and len(parts) % 2 == 0
rows = []
wanted = set()
for header, path in zip(parts[::2], parts[1::2], strict=True):
    assert header.startswith(b":")
    old_mode, mode, old_id, blob_id, status = header[1:].decode().split()
    if mode not in {"000000", "160000"}:
        wanted.add(blob_id)
    rows.append({"path": os.fsdecode(path), "oldMode": old_mode, "mode": mode,
                 "oldObject": old_id, "stagedObject": blob_id, "status": status})
query = "".join(f"{digest}\n" for digest in sorted(wanted)).encode()
sizes = {}
for row in git("cat-file", "--batch-check", input=query).decode().splitlines():
    digest, kind, size = row.split()
    assert digest in wanted and kind == "blob" and digest not in sizes
    sizes[digest] = int(size)
assert set(sizes) == wanted
if sum(sizes.values()) + stamp[2] > 512 * 1024 * 1024:
    raise ValueError("Staged recovery snapshot exceeds 512 MiB")
checked = {}
with ZipFile(destination, "x", ZIP_DEFLATED, compresslevel=3) as archive:
    with index.open("rb") as stream:
        index_hash = file_digest(stream, "sha256").hexdigest()
    archive.write(index, "index")
    for digest, expected_size in sizes.items():
        name = f"blobs/{digest}"
        object_hash = new(algorithm)
        object_hash.update(f"blob {expected_size}\0".encode())
        recovery_hash = sha256()
        read = 0
        with subprocess.Popen(["git", "cat-file", "blob", digest], stdout=subprocess.PIPE, env=environment) as child:
            with archive.open(name, "w") as saved:
                while part := child.stdout.read(1024 * 1024):
                    read += len(part)
                    object_hash.update(part)
                    recovery_hash.update(part)
                    saved.write(part)
            if child.wait() != 0:
                raise OSError(f"Cannot read staged blob {digest}")
        assert read == expected_size and object_hash.hexdigest() == digest
        checked[name] = recovery_hash.hexdigest()
    if identity(index) != stamp or git("rev-parse", "HEAD").decode().strip() != head or git(*arguments) != raw:
        raise OSError("Git staging changed while reading")
    checked["index"] = index_hash
    archive.writestr("manifest.json", json.dumps({
        "head": head, "gitObjectFormat": algorithm, "paths": rows, "entrySha256": checked,
    }, indent=2))
with ZipFile(destination) as archive:
    for name, digest in checked.items():
        with archive.open(name) as contents:
            assert file_digest(contents, "sha256").hexdigest() == digest
print(json.dumps({"stagedPaths": len(rows), "stagedBlobs": len(wanted), "archiveBytes": destination.stat().st_size}))
