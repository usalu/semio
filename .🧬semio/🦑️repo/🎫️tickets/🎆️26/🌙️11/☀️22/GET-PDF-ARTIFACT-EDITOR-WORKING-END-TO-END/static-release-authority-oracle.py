"""🧾️ Cross-check neutral release decisions and the retained release bytes independently."""
import hashlib
import json
from pathlib import Path
import sqlite3

root = Path(__file__).parent
cases = json.loads((root / "static-release-authority.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for name, variation, allowed in cases:
        facts = (
            variation != "failed", variation not in {"capture", "proof"},
            variation != "name", variation not in {"capture", "seal"},
            variation != "site", variation != "missing", variation not in {"asset","missing-asset"}
        )
        permitted, = db.execute("SELECT ? AND ? AND ? AND ? AND ? AND ? AND ?", facts).fetchone()
        assert bool(permitted) == allowed, name

generated = root / "🗑️generated"
capture = (generated / "rel5.json").read_bytes()
assert json.loads(capture)["exit"]["status"] == 0
proof = json.loads((generated / "rel5-coreproof.json").read_text(encoding="utf-8"))
seal = json.loads((generated / "rel5-site-seal.json").read_text(encoding="utf-8"))
assert hashlib.sha256(capture).hexdigest() == proof["captureSha256"] == seal["captureSha256"]
site = generated / "out3"
assert seal["site"] == site.name
for name, artifact in proof["files"].items():
    path = site / proof["directory"].lstrip("/") / name
    with path.open("rb") as stream:
        assert hashlib.file_digest(stream, "sha256").hexdigest() == artifact["sha256"]
    assert path.stat().st_size == artifact["bytes"]
print(f"{len(cases)} neutral release decisions and {len(proof['files'])} actual R5 core deliveries verified")
