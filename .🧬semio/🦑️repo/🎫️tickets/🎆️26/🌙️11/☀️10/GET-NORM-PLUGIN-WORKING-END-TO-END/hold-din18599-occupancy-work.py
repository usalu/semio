from hashlib import sha256
from io import BytesIO
from pathlib import Path
import json
import os
import re
import sys
import tarfile

root = Path.cwd()
inventory = Path(sys.argv[1])
prefix = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/"
names = set(re.findall(r"^\x2d `([^`]+)`$", inventory.read_text(), re.MULTILINE))
assert sum(name.startswith(prefix) for name in names) == 313
assert all(name.startswith(prefix) or Path(name).parent == inventory.parent for name in names)
assert len(names) == 320, len(names)
paths = {name: root / name for name in sorted(names)}
assert all(path.is_file() and path.resolve() == path for path in paths.values())
members = {name: path.read_bytes() for name, path in paths.items()}
digests = {name: sha256(value).hexdigest() for name, value in members.items()}
archive = Path.home() / ".local/share/semio/source-recovery/norm-din18599-occupancy-work-2026-12-13-0054.tgz"
with archive.open("xb") as stream:
    os.fchmod(stream.fileno(), 0o600)
    with tarfile.open(fileobj=stream, mode="w:gz") as packed:
        for name, value in (*members.items(), ("sha256.json", json.dumps(digests, ensure_ascii=False).encode())):
            entry = tarfile.TarInfo(name)
            entry.mode = 0o600
            entry.size = len(value)
            packed.addfile(entry, BytesIO(value))
with tarfile.open(archive, mode="r:gz") as packed:
    assert json.load(packed.extractfile("sha256.json")) == digests
    assert all(sha256(packed.extractfile(name).read()).hexdigest() == digest for name, digest in digests.items())
changed = [name for name, path in paths.items() if sha256(path.read_bytes()).hexdigest() != digests[name]]
assert not changed, changed
print("Verified", len(members), "source paths", archive.name, sha256(archive.read_bytes()).hexdigest())
