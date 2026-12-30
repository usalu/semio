from hashlib import file_digest, sha256
from pathlib import Path, PurePosixPath
import json
import sys

root = Path(sys.argv[1]).resolve()
raw = (root / "semio-release.json").read_bytes()
manifest = json.loads(raw)
assert manifest["kind"] == "preview"
worker = (root / "semio-offline.js").read_bytes()
assert worker.startswith(b"const RELEASE = " + raw + b";\n")
inventory = json.dumps([manifest["kind"], manifest["files"]], ensure_ascii=False, separators=(",", ":")).encode()
assert sha256(inventory).hexdigest() == manifest["version"]
names = set()
for row in manifest["files"]:
    name = row["path"]
    relative = PurePosixPath(name)
    assert not relative.is_absolute() and ".." not in relative.parts and name not in names, name
    names.add(name)
    path = root / relative
    assert path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root), name
    assert path.stat().st_size == row["bytes"], name
    with path.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == row["sha256"], name
print(f"Historical Pages preview {manifest['version']}: checked {len(names)} files, worker header and preview identity")
