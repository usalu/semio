"""📦 Trace the ARM64 viewer package through the retained, verified Noble archive."""

from hashlib import sha256
from io import BytesIO
from pathlib import Path
import json
import lzma
import re
import tarfile
import urllib.request

generated = Path(__file__).resolve().parent / "🗑️generated"
archive = generated / "devcontainer-apt/dists/noble"
index_path = "universe/binary-arm64/Packages.xz"
release = (archive / "InRelease").read_bytes()
index = (archive / index_path).read_bytes()
digest, size = re.search(rb"^ ([a-f0-9]{64})\s+(\d+) " + index_path.encode() + rb"$", release, re.M).groups()
assert len(index) == int(size) and sha256(index).hexdigest() == digest.decode()
rows = (dict(l.split(": ", 1) for l in entry.splitlines() if ": " in l and not l.startswith(" "))
        for entry in lzma.decompress(index).decode().split("\n\n"))
row, = (r for r in rows if r.get("Package") == "f3d" and r.get("Architecture") == "arm64")
path, size, digest = row["Filename"], int(row["Size"]), row["SHA256"]
assert re.fullmatch(r"pool/universe/f/f3d/f3d_[A-Za-z0-9.+~-]+_arm64\.deb", path)
assert 0 < size < 2 * 1024**2
with urllib.request.urlopen("https://ports.ubuntu.com/ubuntu-ports/" + path, timeout=60) as response:
    package = response.read(size + 1)
assert len(package) == size and sha256(package).hexdigest() == digest
assert package.startswith(b"!<arch>\n")
members, at = {}, 8
while at < len(package):
    header = package[at:at + 60]
    assert header[58:60] == b"`\n"
    name, count = header[:16].decode().strip().rstrip("/"), int(header[48:58])
    start = at + 60
    members[name] = package[start:start + count]
    at = start + count + (count % 2)
for kind in ("control", "data"):
    name, = (k for k in members if k.startswith(kind + ".tar."))
    with tarfile.open(fileobj=BytesIO(members[name]), mode="r:*") as stream:
        if kind == "control":
            text = stream.extractfile("./control").read().decode()
            fields = dict(line.split(": ", 1) for line in text.splitlines() if ": " in line and not line.startswith(" "))
            assert (fields["Package"], fields["Architecture"], fields["Version"]) == ("f3d", "arm64", row["Version"])
        else:
            elf = stream.extractfile("./usr/bin/f3d").read(20)
            assert elf[:6] == b"\x7fELF\x02\x01" and int.from_bytes(elf[18:20], "little") == 183
output = generated / "devcontainer-f3d-arm64.deb"
output.write_bytes(package)
print(json.dumps({"version": row["Version"], "architecture": row["Architecture"], "bytes": size,
                  "sha256": digest, "inReleaseSha256": sha256(release).hexdigest(), "elfMachine": 183}))
