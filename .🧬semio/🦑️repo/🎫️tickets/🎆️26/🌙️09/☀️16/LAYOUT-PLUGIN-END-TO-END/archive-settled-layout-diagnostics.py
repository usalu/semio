import hashlib
import json
import os
import re
import stat
import subprocess
import sys
import tarfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
backing = Path("/Users/ueli/.l/3f08/x/p-16c1dec9/m")
runs = backing / "components/runs"
closed = {
    "wQjW167": ("pd336a9", "layout-dec20-canonical-pixels-prototype.log"),
    "w7Fs1wN": ("pc0a134", "layout-dec20-png-checksum-prototype.log"),
}
archive = generated / "layout-dec21-closed-codec-diagnostics.tgz"
index = generated / "layout-dec21-closed-codec-diagnostics.json"

def identity(file):
    row = file.lstat()
    assert stat.S_ISREG(row.st_mode) and row.st_nlink == 1, file
    return (row.st_dev, row.st_ino, row.st_size, row.st_mtime_ns, row.st_ctime_ns)

def file_digest(file):
    fd = os.open(file, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def verify_settled():
    leases = subprocess.check_output(["repo", "leases", "status", "--all", "--json"], text=True)
    for generation, (lane, transcript) in closed.items():
        evidence = (generated / transcript).read_text()
        assert "Cancelled (SIGTERM); leases released." in evidence and "/runs/" + generation in evidence
        assert generation not in leases and lane not in leases
        assert not (backing / "u/l" / lane).exists()
        root = runs / generation
        assert root.is_dir() and not root.is_symlink()
        open_files = subprocess.run(["/usr/sbin/lsof", "-nP", "+D", str(root)], capture_output=True, text=True)
        assert open_files.returncode == 1 and not open_files.stdout.strip() and not open_files.stderr.strip(), open_files.stderr

verify_settled()
assert generated.stat().st_dev != runs.stat().st_dev
files = {}
for generation in closed:
    for folder in ("cs", "l"):
        directory = runs / generation / folder
        assert directory.is_dir() and not directory.is_symlink()
        for file in sorted(directory.iterdir()):
            stamp = identity(file)
            digest = file_digest(file)
            assert identity(file) == stamp
            if folder == "cs":
                assert re.fullmatch(r"[a-f0-9]{64}", file.name) and digest == file.name
            else:
                assert re.fullmatch(r"(cargo-prototype-00\.(log|jsonl)|unit-graph-prototype-00\.json)", file.name)
            files[str(file.relative_to(runs))] = (stamp, digest)
assert len(files) > 10
print(json.dumps({"files": len(files), "logicalBytes": sum(row[0][2] for row in files.values()), "apply": "--apply" in sys.argv}))
if "--apply" not in sys.argv:
    raise SystemExit(0)

assert not archive.exists() and not index.exists()
with tarfile.open(archive, "x:gz", compresslevel=3) as bundle:
    for name in files:
        bundle.add(runs / name, arcname=name, recursive=False)
seen = set()
with tarfile.open(archive, "r:gz") as bundle:
    for entry in bundle:
        assert entry.isfile() and entry.name in files and entry.name not in seen
        stamp, digest = files[entry.name]
        assert entry.size == stamp[2]
        with bundle.extractfile(entry) as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == digest
        seen.add(entry.name)
assert seen == files.keys()
with index.open("x") as stream:
    json.dump(files, stream)
verify_settled()
for name, (stamp, digest) in files.items():
    file = runs / name
    assert identity(file) == stamp and file_digest(file) == digest and identity(file) == stamp
before = os.statvfs(backing)
for name, (stamp, _) in files.items():
    file = runs / name
    assert identity(file) == stamp
    file.unlink()
after = os.statvfs(backing)
print(json.dumps({"verified": len(seen), "freeBytesBefore": before.f_bavail * before.f_frsize, "freeBytesAfter": after.f_bavail * after.f_frsize, "archive": str(archive)}))
