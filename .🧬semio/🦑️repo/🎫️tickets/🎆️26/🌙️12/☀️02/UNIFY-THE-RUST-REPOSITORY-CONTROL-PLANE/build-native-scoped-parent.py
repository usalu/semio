"""🎯 Build and freeze one linked scoped capacity subject after the focused Rust suites."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
generated = ticket / "🗑️generated"
materials = (ticket / "native-scoped-parent-materials.txt").read_text().splitlines()
digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
witness = lambda: {path: digest(workspace / path) for path in [*materials, "Cargo.lock"]}
before = witness()
build = ticket / "verify-native.py"
for name, arguments in [
    ("native-scoped-parent-rust", ["test", "--locked", "-p", "semio-framework-capacity-ledger",
                                  "-p", "semio-framework-capacity-run-admission", "-p",
                                  "semio-framework-capacity-decision", "--lib"]),
    ("native-scoped-parent-cli", ["build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo"]),
]:
    subprocess.run([sys.executable, build, name, *arguments], check=True)
after = witness()
assert before == after, [path for path in before if before[path] != after[path]]
cli = generated / "entry" / "debug" / "repo"
sha = digest(cli)
directory = generated / "cs" / ("scoped-native-" + sha[:12])
directory.mkdir(parents=True, exist_ok=True)
frozen = directory / "repo"
if not frozen.exists():
    if sys.platform == "darwin":
        subprocess.run(["/bin/cp", "-c", cli, frozen], check=True)
    else:
        shutil.copy2(cli, frozen)
assert digest(frozen) == sha
receipt = {"repo": str(frozen), "sha256": sha, "materials": after}
(generated / "routes" / "native-scoped-parent-actor.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(receipt, ensure_ascii=False))
