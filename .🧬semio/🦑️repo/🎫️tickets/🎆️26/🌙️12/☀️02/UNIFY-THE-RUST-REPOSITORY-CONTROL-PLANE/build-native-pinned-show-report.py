"""📋️ Build and freeze one Native Graph public query actor under a normal grant."""
from hashlib import sha256
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
mode = sys.argv[1] if len(sys.argv)>1 else "pinned-show-report"
scopes = {"pinned-show-report": "pinned_ingress_requires_the_exact_semio_catalogue_or_project",
          "stale-current-project": "current_assembly", "stale-current-reports": "current_assembly",
          "borrowed-current": "current_graph_requires_a_complete_borrowed_capacity_claim"}
material = (ticket / f"native-{mode}-materials.txt").read_text().splitlines()


def digest(path):
    value = sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def source():
    return {path: digest(root / path) for path in [*material, "Cargo.lock"]}


before = source()
runner = [sys.executable, str(ticket / "verify-native.py")]
subprocess.run([*runner, mode+"-build-unit", "test", "--locked", "-p",
                "semio-framework-repo-graph-generation-reader", "--lib",
                scopes[mode]], check=True)
subprocess.run([*runner, mode+"-cli", "build", "--locked", "-p", "semio-framework-repo-cli",
                "--bin", "repo"], check=True)
assert source() == before, "Graph query sources changed during build"
actor = generated / "entry/debug/repo"
checksum = digest(actor)
directory = generated / "cs" / (mode + "-" + checksum[:12])
directory.mkdir(parents=True, exist_ok=True)
target = directory / "repo"
shutil.copy2(actor, target)
assert digest(target) == checksum
result = {"path": str(target), "sha256": checksum, "materials": before}
(generated / "routes" / (mode+"-actor.json")).write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"path": str(target), "sha256": checksum}, ensure_ascii=False))
