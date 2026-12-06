"""🧪 Freeze the shared capacity and ordered-inventory debug CLI with its source witnesses."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys

ticket=Path(__file__).parent
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
routes=generated/"routes"
materials=(ticket/"capacity-observed-tree-materials.txt").read_text().splitlines()
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
environment=dict(os.environ,SEMIO_CROSS_CARGO=str(rustc.with_name("cargo")))
inventory=json.loads((routes/"release-indexed-snapshot-cc38805957ca.json").read_bytes())
selected=[path for path in inventory if any(part in path for part in ("🚶️walk","ordered-inventory.json","🗂️codebase/🧪️tests/🔬️unit","🏠️workspace/🦀️.rs","📡️glob-vectors.json"))]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def witness():
    return {path:digest(root/path) for path in dict.fromkeys((*materials,*selected,"Cargo.lock","Cargo.toml"))}


before=witness()
assert all(before[path]==inventory[path] for path in selected), {path for path in selected if before[path]!=inventory[path]}
(routes/"capacity-observed-tree-before.json").write_text(json.dumps(before,ensure_ascii=False,indent=2)+"\n")
subprocess.run([sys.executable,ticket/"verify-native.py","capacity-observed-tree-cli","build","--locked","-p","semio-framework-repo-cli","--bin","repo"],env=environment,check=True)
after=witness()
assert before==after, {path:(sha,after[path]) for path,sha in before.items() if sha!=after[path]}
binary=generated/"entry/debug/repo"
sha=digest(binary)
frozen=generated/"cs"/("capacity-trees-"+sha[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists():
    shutil.copy2(binary,frozen)
    frozen.chmod(0o555)
assert digest(frozen)==sha
(routes/"capacity-observed-tree-cli.json").write_text(json.dumps({"binary":str(frozen),"sha256":sha,"materials":before,
    "orderedInventory":selected},ensure_ascii=False,indent=2)+"\n")
print(frozen,sha,flush=True)
