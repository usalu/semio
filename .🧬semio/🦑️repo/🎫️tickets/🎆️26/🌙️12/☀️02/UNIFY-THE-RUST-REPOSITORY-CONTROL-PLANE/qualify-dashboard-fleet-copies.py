"""🪟 Benchmark framing and exercise the copied fleet snapshots through the standalone."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
view = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
materials = [view / name for name in ("🌀️daemon/📊️fleet/🦀️.rs", "🌀️daemon/✉️ipc/🦀️.rs")]

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def verify_sources():
    return {str(path): digest(root / path) for path in materials}

def run(script, *args):
    subprocess.run([sys.executable, ticket / script, *args], cwd=root, check=True)

sources = verify_sources()
baseline = generated / "cs/dashboard-startup-current/semio"
assert digest(baseline) == "e710fe941fd24e19c79bf990886c71ba8349f564bc18f56a26cf515a8097bb46"
run("verify-dashboard-control-frames.py", "--benchmark", "--output", generated / "dashboard-control-frame-cost.json")
run("verify-native.py", "dashboard-fleet-copy-cli", "build", "--locked", "-p", "semio-framework-repo-dashboard", "--bin", "semio")
assert verify_sources() == sources
source = generated / "entry/debug/semio"
target = generated / "cs/dashboard-fleet-copy/semio"
target.parent.mkdir(parents=True, exist_ok=True)
if not target.exists():
    os.link(source, target)
assert digest(target) == digest(source)
print(json.dumps({"candidate": str(target), "sha256": digest(target), "sources": sources}), flush=True)
run("inspect-dashboard-retained.py", target, "--baseline", baseline, "--repetitions", "3", "--output",
    generated / "dashboard-fleet-copy-paired.json")
assert verify_sources() == sources
