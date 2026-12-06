"""🎛️ Freeze the noninteractive dashboard command and the inventory inputs used by its qualification."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
previous = json.loads((routes / "dashboard-catalog-recovery-actor.json").read_text())

def digest(path):
    with path.open("rb") as source:
        hasher = hashlib.sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            hasher.update(block)
        return hasher.hexdigest()

materials = {name: digest(Path(name)) for name in previous["inputs"]}
subprocess.run([sys.executable, ticket / "verify-native.py", "dashboard-catalog-known-bind", "build",
                "--locked", "-p", "semio-framework-repo-dashboard", "--bin", "semio"], check=True)
assert all(digest(Path(name)) == expected for name, expected in materials.items())
actor = generated / "entry/debug/semio"
sha = digest(actor)
frozen = generated / "cs" / ("catalog-known-" + sha[:12]) / "semio"
frozen.parent.mkdir(parents=True, exist_ok=True)
if not frozen.exists():
    shutil.copy2(actor, frozen)
assert digest(frozen) == sha
receipt = dict(binary=str(frozen), sha256=sha, inputs=materials)
(routes / "dashboard-catalog-known-actor.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + chr(10))
print(frozen)
