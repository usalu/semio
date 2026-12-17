"""Archive and verify old, unopened XLSX diagnostic outputs before reclaiming copies."""
from pathlib import Path
import gzip
import json
import os
import shutil
import stat
import subprocess
import sys
import tarfile
import time
import unicodedata

ticket = Path(sys.argv[1])
root = (ticket / "🗑️generated").resolve()
assert root.name == "🗑️generated" and root.parent == ticket.resolve()
limit = time.time() - 24 * 60 * 60
name = "xlsx-diagnostics-reclaim-dec12.tar.gz"
archive_path = root / name
partial = root / (name + ".partial")

def normalize(path):
    return unicodedata.normalize("NFC", str(path))

def open_paths():
    result = subprocess.run(["/usr/sbin/lsof", "-nP", "-Fpn"], capture_output=True, text=True, timeout=30)
    assert result.returncode == 0 and result.stdout.startswith("p"), "Live open-file census failed"
    return {normalize(line[1:]) for line in result.stdout.splitlines() if line.startswith("n/")}

def fingerprint(path):
    file = path.lstat()
    assert stat.S_ISREG(file.st_mode) and file.st_uid == os.getuid() and file.st_nlink == 1
    return (file.st_ino, file.st_size, file.st_mtime_ns, file.st_blocks * 512)

def digest(path):
    with path.open("rb") as file:
        return hashlib_digest(file)

def hashlib_digest(file):
    import hashlib
    return hashlib.file_digest(file, "sha256").hexdigest()

initial_open = open_paths()
chosen = {}
for path in sorted(root.glob("*.log")):
    details = path.lstat()
    if details.st_mtime >= limit or details.st_size < 1<<20:
        continue
    if not stat.S_ISREG(details.st_mode) or details.st_uid != os.getuid() or details.st_nlink != 1:
        continue
    if normalize(path) in initial_open:
        continue
    state = fingerprint(path)
    chosen[path.name] = (state, digest(path))
    assert fingerprint(path) == state
assert chosen, "No eligible diagnostics"
free_before = shutil.disk_usage(root).free
assert free_before > 256 << 20, "Insufficient space to safely create the archive"
assert not archive_path.exists() and not partial.exists()
with partial.open("xb") as file, gzip.GzipFile(filename="", fileobj=file, mode="wb", compresslevel=4, mtime=0) as compressed, tarfile.open(fileobj=compressed, mode="w") as archive:
    for name_in_archive, (state, _) in chosen.items():
        path = root / name_in_archive
        assert fingerprint(path) == state
        archive.add(path, arcname=name_in_archive, recursive=False)
        if shutil.disk_usage(root).free < 128 << 20:
            raise OSError("Stopped archival before writing into the low-space reserve")
partial.rename(archive_path)
with tarfile.open(archive_path) as archive:
    seen = set()
    for member in archive:
        assert member.isfile() and member.name in chosen and member.name not in seen
        state, expected = chosen[member.name]
        assert member.size == state[1] and hashlib_digest(archive.extractfile(member)) == expected
        seen.add(member.name)
    assert seen == set(chosen)
after_open = open_paths()
receipt = {
    "archive": name,
    "archive_sha256": digest(archive_path),
    "members": {path: {"sha256": sha, "bytes": state[1], "mtime_ns": state[2], "allocated_bytes": state[3]}
        for path, (state, sha) in chosen.items()},
}
(root / (name + ".json")).write_text(json.dumps(receipt, indent=2) + "\n")
removed = []
for name_in_archive, (state, expected) in chosen.items():
    path = root / name_in_archive
    if normalize(path) in after_open or not path.exists():
        continue
    if fingerprint(path) != state or digest(path) != expected or fingerprint(path) != state:
        continue
    path.unlink()
    removed.append(name_in_archive)
result = {
    "paths": removed, "allocated_bytes": sum(chosen[path][0][3] for path in removed),
    "free_before": free_before, "free_after": shutil.disk_usage(root).free,
    "archive_sha256": receipt["archive_sha256"],
}
(root / "xlsx-diagnostics-reclaim-dec12-removed.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({**result, "members": len(chosen), "paths": len(removed), "archive_bytes": archive_path.stat().st_size}))
