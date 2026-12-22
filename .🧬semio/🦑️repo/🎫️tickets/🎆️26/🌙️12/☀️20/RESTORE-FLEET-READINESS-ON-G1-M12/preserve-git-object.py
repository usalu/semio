import hashlib
import io
import json
import subprocess
import tarfile
from pathlib import Path

oid = "11f1501c8838e9019a371cf6035b3ab26c150669"
archive = Path(__file__).parent / "🗑️generated" / "git-object-content.tar.gz"
result = subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "cat-file", "blob", oid], capture_output=True, check=True)
data = result.stdout
digest = hashlib.sha256(data).hexdigest()
manifest = json.dumps({"object": oid, "type": "blob", "bytes": len(data), "sha256": digest, "compressedBytesVerified": False}).encode()
with tarfile.open(archive, "x:gz") as output:
    for name, value in (("content", data), ("manifest.json", manifest)):
        info = tarfile.TarInfo(name)
        info.size = len(value)
        info.mode = 0o600
        output.addfile(info, io.BytesIO(value))
with tarfile.open(archive, "r:gz") as saved:
    if hashlib.sha256(saved.extractfile("content").read()).hexdigest() != digest:
        raise RuntimeError("archived Git content mismatch")
print(json.dumps({"object": oid, "bytes": len(data), "contentSha256": digest, "archiveSha256": hashlib.sha256(archive.read_bytes()).hexdigest(), "compressedBytesVerified": False}))
