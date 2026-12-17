from hashlib import sha256
from pathlib import Path
import os
import sys
import tempfile

path = Path(sys.argv[1])
before = path.read_bytes()
assert sha256(before).hexdigest() == "4ad7956d8e48b23906b93f9d2e55c9a01ad29e7166691451b61f243ed14ce2bb"
assert before.count(b"use semio_os_store_canonical_json::ArtifactCanonicalJson;") == 1
assert before.count(b"crate::batch_digest::") == 5
after = before.replace(b"use semio_os_store_canonical_json::ArtifactCanonicalJson;", b"use semio_os_store_canonical_json::{batch_digest, ArtifactCanonicalJson};")
after = after.replace(b"crate::batch_digest::", b"batch_digest::")
archive = Path.home() / ".local/share/semio/source-recovery/repo-one-item-operation-wire-preimage-2026-12-13-0044.rs"
with archive.open("xb") as stream:
    os.fchmod(stream.fileno(), 0o600)
    stream.write(before)
assert archive.read_bytes() == before
scratch = Path(__file__).parent / "🗑️generated"
scratch.mkdir(exist_ok=True)
with tempfile.NamedTemporaryFile(dir=scratch, delete=False) as stream:
    stream.write(after)
    temp = Path(stream.name)
try:
    temp.chmod(path.stat().st_mode & 0o777)
    assert path.read_bytes() == before
    os.replace(temp, path)
finally:
    temp.unlink(missing_ok=True)
assert path.read_bytes() == after
print(path, sha256(before).hexdigest(), sha256(after).hexdigest())
