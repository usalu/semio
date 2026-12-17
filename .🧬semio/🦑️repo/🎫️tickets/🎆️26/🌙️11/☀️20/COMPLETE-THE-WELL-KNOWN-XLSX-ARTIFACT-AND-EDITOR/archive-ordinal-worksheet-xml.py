"""Archive exact local and coordinator inputs alongside each independently staged split."""
from hashlib import sha256
from pathlib import Path
import gzip
import io
import json
import tarfile
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
split = generated / "worksheet-xml"
ordinal = generated / "ordinal-address"
members = {}

def add(path, expected=None, archive_path=None):
    data = path.read_bytes()
    if expected is not None:
        assert sha256(data).hexdigest() == expected, str(path)
    name = archive_path or path.relative_to(generated).as_posix()
    if name in members:
        assert members[name] == data
    members[name] = data
    return data

for stage in (split, split / "peer"):
    manifest = json.loads(add(stage / "paths.json"))
    add(stage / "worksheet-xml.patch")
    for path, hashes in manifest.items():
        candidate = hashes["candidate"]
        base = hashes["base"]
        if candidate is not None:
            add(stage / "blobs" / candidate, candidate)
        if stage == split and base is not None:
            add(Path(path), base, f"local-preimages/{base}")

for name in ("bases.json", "worksheet-ordinal.patch", "address.rs", "identity.rs",
        "peer-fold.json", "peer-variants.tar.gz", "peer-stage/ordinal-peer.patch",
        "peer-stage/address.rs", "peer-stage/identity.rs", "peer-stage/receipt.json"):
    add(ordinal / name)
for path, digest in json.loads((ordinal / "bases.json").read_text()).items():
    add(Path(path), digest, f"local-preimages/{digest}")
for name in ("split-peer-fold.json", "split-peer.tar.gz", "split-peer-dependency.tar.gz"):
    add(generated / name)
verified = {name: sha256(data).hexdigest() for name, data in members.items()}
members["sha256.json"] = json.dumps(verified, sort_keys=True, indent=2).encode() + b"\n"
output = generated / "xlsx-ordinal-worksheet-xml-stage.tar.gz"
with output.open("wb") as file, gzip.GzipFile(filename="", fileobj=file, mode="wb", mtime=0) as compressed, tarfile.open(fileobj=compressed, mode="w") as archive:
    for name, data in sorted(members.items()):
        member = tarfile.TarInfo(name)
        member.size = len(data)
        archive.addfile(member, io.BytesIO(data))
with tarfile.open(output) as archive:
    assert set(archive.getnames()) == set(members)
    assert all(sha256(archive.extractfile(name).read()).hexdigest() == digest for name, digest in verified.items())
print(json.dumps({"members": len(members), "bytes": output.stat().st_size, "sha256": sha256(output.read_bytes()).hexdigest()}))
