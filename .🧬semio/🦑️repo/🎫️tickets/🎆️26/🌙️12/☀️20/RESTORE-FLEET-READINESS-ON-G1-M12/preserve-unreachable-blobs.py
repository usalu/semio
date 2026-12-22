import hashlib
import io
import json
import subprocess
import tarfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
search = json.loads((generated / "unreachable-blob-search.json").read_text())
archive = generated / "recovered-remote-blobs.tar.gz"
digest = lambda data: hashlib.sha256(data).hexdigest()
with tarfile.open(archive, "x:gz") as output:
    for row in search["matches"]:
        result = subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "cat-file", "blob", row["oid"]], capture_output=True, check=True)
        data = result.stdout
        if len(data) != row["bytes"] or digest(data) != row["sha256"]:
            raise RuntimeError(f"object mismatch: {row['oid']}")
        info = tarfile.TarInfo(row["sha256"])
        info.size = len(data)
        info.mode = 0o600
        output.addfile(info, io.BytesIO(data))
        print(f"preserved {row['sha256']}", flush=True)
    manifest = json.dumps(search["matches"], ensure_ascii=False).encode()
    info = tarfile.TarInfo("manifest.json")
    info.size = len(manifest)
    info.mode = 0o600
    output.addfile(info, io.BytesIO(manifest))
with tarfile.open(archive, "r:gz") as saved:
    for row in search["matches"]:
        data = saved.extractfile(row["sha256"]).read()
        if len(data) != row["bytes"] or digest(data) != row["sha256"]:
            raise RuntimeError(f"archive mismatch: {row['sha256']}")
print(json.dumps({"archive": str(archive), "sha256": digest(archive.read_bytes()), "verified": len(search["matches"])}), flush=True)
