"""📖 Fetch a pinned macOS ext4 reader into private proof scratch without installing it."""
import hashlib
import io
import json
from pathlib import Path
import tarfile
from urllib.request import Request, urlopen

scratch = Path(__file__).parent / "🗑️generated" / "linux-installation-export" / "reader"
scratch.mkdir(parents=True, exist_ok=True)
digest = "0973c1fb0fbc8a20d7890376c52e992ba79433ee7e3fd79a43639f318bf35ee2"
repository = "homebrew/core/e2fsprogs"
with urlopen(f"https://ghcr.io/token?service=ghcr.io&scope=repository:{repository}:pull", timeout=15) as response:
    token = json.loads(response.read(32768))["token"]
request = Request(f"https://ghcr.io/v2/{repository}/blobs/sha256:{digest}", headers={"Authorization": "Bearer " + token})
with urlopen(request, timeout=30) as response:
    content = response.read(8 * 1024**2 + 1)
assert len(content) <= 8 * 1024**2 and hashlib.sha256(content).hexdigest() == digest
with tarfile.open(fileobj=io.BytesIO(content), mode="r:gz") as archive:
    prefix = "e2fsprogs/1.47.4/"
    programs = {"sbin/" + name for name in ("debugfs", "dumpe2fs")}
    members = [row for row in archive if row.name.removeprefix(prefix) in programs and row.name.startswith(prefix)
               or row.name.startswith(prefix + "lib/") and row.name.endswith(".dylib")]
    assert programs <= {row.name.removeprefix(prefix) for row in members}
    assert len(members) <= 20 and sum(row.size for row in members) <= 16 * 1024**2
    archive.extractall(scratch, members=members, filter="data")
binary = scratch / prefix / "sbin/debugfs"
assert binary.is_file() and not binary.is_symlink()
print(binary)
