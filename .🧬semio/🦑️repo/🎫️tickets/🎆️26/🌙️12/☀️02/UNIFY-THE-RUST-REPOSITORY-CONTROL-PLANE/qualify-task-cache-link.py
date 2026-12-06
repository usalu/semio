"""🔏 Build and attest the native task-cache status subject."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
materials = (ticket / "native-task-cache-status-materials.txt").read_text().splitlines()
materials.extend(sys.argv[1:])

def digest(path):
    with path.open("rb") as source:
        result = hashlib.sha256()
        for data in iter(lambda: source.read(1024 * 1024), b""):
            result.update(data)
    return result.hexdigest()

def witness():
    return {path: digest(root / path) for path in materials}

def cargo(label, *args):
    subprocess.run([sys.executable, ticket / "verify-native.py", label, *args], check=True)

before = witness()
cargo("task-cache-native-leaf", "test", "--locked", "-p", "semio-framework-repo-task-cache-status", "--lib")
cargo("task-cache-native-cli", "build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo")
assert witness() == before, "task-cache sources changed during compilation"
native = generated / "entry" / "debug" / "repo"
sha = digest(native)
binary = generated / "cs" / f"task-cache-{sha[:12]}" / "repo"
binary.parent.mkdir(parents=True, exist_ok=True)
shutil.copy2(native, binary)
assert digest(binary) == sha
receipt = {"binary": str(binary), "sha256": sha, "materials": before}
(generated / "routes" / "task-cache-native-subject.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(binary, sha, flush=True)
