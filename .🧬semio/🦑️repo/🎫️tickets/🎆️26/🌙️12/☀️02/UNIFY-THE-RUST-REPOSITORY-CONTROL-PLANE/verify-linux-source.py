"""🧪 Exercise the Linux view's checksum and mode verifier with independent Python fixtures."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    sandbox = Path(directory).resolve()
    view = sandbox / "source"
    view.mkdir()
    rows = []
    for name in ("AGENTS.md", "Cargo.toml", "Cargo.lock", "package.json"):
        path = view / name
        data = name.encode()
        path.write_bytes(data)
        path.chmod(0o644)
        rows.append({"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "mode": 0o644})
    (view / "doc").symlink_to("AGENTS.md")
    rows.append({"path": "doc", "link": "AGENTS.md"})
    manifest = sandbox / "source.json"
    record = json.dumps({"version": 1, "files": rows}).encode()
    manifest.write_bytes(record)
    command = [sys.argv[1], ticket / "verify-linux-source.mjs", view, manifest, hashlib.sha256(record).hexdigest()]
    verified = subprocess.run(command, capture_output=True, check=True, text=True, timeout=10)
    assert "SEMIO_LINUX_IMMUTABLE_SOURCE_VERIFIED" in verified.stdout
    (view / "AGENTS.md").write_bytes(b"CHANGED!!")
    assert subprocess.run(command, capture_output=True, timeout=10).returncode == 1
    (view / "AGENTS.md").write_bytes(b"AGENTS.md")
    (view / "Cargo.lock").chmod(0o600)
    assert subprocess.run(command, capture_output=True, timeout=10).returncode == 1
print("Read-only verifier accepted the independent manifest and refused changed bytes and mode")
