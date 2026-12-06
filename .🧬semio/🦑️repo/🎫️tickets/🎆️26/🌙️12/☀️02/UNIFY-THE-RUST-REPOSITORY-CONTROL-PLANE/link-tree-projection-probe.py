"""🔗 Link a headless measurement using the already compiled owner libraries."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
compiler, deps = (Path(arg).resolve() for arg in sys.argv[1:3])
label = sys.argv[3]
before_ms = Path(sys.argv[4]).stat().st_mtime_ns if len(sys.argv) > 4 else None
binary = generated / "routes" / f"tree-projection-{label}"

def owner(name):
    candidates = [path for path in deps.glob(f"lib{name}-*.rlib") if before_ms is None or path.stat().st_mtime_ns <= before_ms]
    return max(candidates, key=lambda path: path.stat().st_mtime_ns)

libraries = {name: owner(name) for name in ("semio_framework_repo_graphql", "semio_framework_repo_graphql_fs")}
command = [compiler, "--edition=2021", "-C", "debuginfo=0", "-L", f"dependency={deps}"]
for name, path in libraries.items():
    command.extend(["--extern", f"{name}={path}"])
subprocess.run([*command, ticket / "measure-tree-projection.rs", "-o", binary], check=True)
report = {"binary": str(binary), "sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
          "libraries": {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in libraries.values()}}
(generated / "routes" / f"tree-projection-{label}-subject.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(binary)
