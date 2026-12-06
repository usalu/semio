"""🔎 Build and attest the scoped tree candidate and its narrow inventory tests."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
arguments = sys.argv[1:]
dense = "--dense" in arguments
export = "--export" in arguments
label = "export-interrupt" if export else "dense-tree" if dense else "scoped-trees"
roster = "scoped-tree" if label == "scoped-trees" else label
materials = (ticket / f"{roster}-materials.txt").read_text().splitlines()
materials.extend(path for path in arguments if path not in {"--dense", "--export"})
if dense:
    materials.extend((ticket / "dense-tree-link-materials.txt").read_text().splitlines())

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
if export:
    cargo(label + "-events", "test", "--locked", "-p", "semio-framework-repo-events", "--lib")
elif dense:
    cargo(label + "-codebase", "test", "--locked", "-p", "semio-framework-repo-codebase", "--lib")
    cargo(label + "-graphql-fs", "test", "--locked", "-p", "semio-framework-repo-graphql-fs", "--lib")
cargo(label + "-cli", "build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo")
assert witness() == before, "scoped-tree source changed during compilation"
native = generated / "entry" / "debug" / "repo"
sha = digest(native)
binary = generated / "cs" / f"{label}-{sha[:12]}" / "repo"
binary.parent.mkdir(parents=True, exist_ok=True)
shutil.copy2(native, binary)
assert digest(binary) == sha
receipt = {"binary": str(binary), "sha256": sha, "materials": before}
(generated / "routes" / f"{label}-subject.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(binary, sha, flush=True)
if not (dense or export):
    cargo(label + "-codebase", "test", "--locked", "-p", "semio-framework-repo-codebase", "--lib")
    cargo(label + "-graphql", "test", "--locked", "-p", "semio-framework-repo-graphql", "--lib")
    cargo(label + "-dashboard", "test", "--locked", "-p", "semio-framework-repo-dashboard-repo-domain", "--lib")
