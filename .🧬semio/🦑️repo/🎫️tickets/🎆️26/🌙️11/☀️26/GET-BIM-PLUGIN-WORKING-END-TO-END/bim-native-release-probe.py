import hashlib
import json
import mmap
import sys
from pathlib import Path

registry = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json").read_bytes()
registry_sha256 = hashlib.sha256(registry).hexdigest()
assert registry_sha256 == sys.argv[1], "The live tool registry has changed since native release capture"
base = Path.home() / ".local/share/semio/repo"
pointer = json.loads((base / "current.json").read_text())
generation = pointer["generation"]
assert len(generation) == 64 and all(char in "0123456789abcdef" for char in generation)
if generation == sys.argv[2]:
    print(json.dumps({"state": "awaiting-release", "generation": generation}))
    sys.exit()

root = base / "g" / generation
exe = root / ("repo.exe" if sys.platform == "win32" else "repo")
receipt = json.loads((root / "release-source.json").read_text())
pair = json.loads((root / "pair.json").read_text())
assert receipt["version"] == 1 and pair["version"] == 1
with exe.open("rb") as binary:
    size = exe.stat().st_size
    with mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as mapped:
        assert mapped.find(registry) >= 0, "The installed executable does not embed this tool registry"
        digest = hashlib.sha256(mapped).hexdigest()
    assert receipt["binary"]["bytes"] == size
    assert receipt["binary"]["sha256"] == digest
    assert pair["frontend"] == digest
assert json.loads((base / "current.json").read_text()) == pointer, "The release changed during verification"
print(json.dumps({"state": "ready", "generation": generation, "binary": str(exe), "sha256": digest, "releaseSource": receipt["source"], "registrySha256": registry_sha256}))
