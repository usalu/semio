"""🎛️ Freeze a development dashboard with its exact paging materials."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
generated = ticket / "🗑️generated"
materials_path = generated / "routes/dashboard-session-page-materials.json"
expected = json.loads(materials_path.read_bytes())

def digested(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def verify():
    actual = {name: digested(workspace / name) for name in expected}
    if expected != actual:
        raise ValueError(f"Paging inputs changed: {[name for name in actual if expected[name] != actual[name]]}")

verify()
runner = [sys.executable, str(ticket / "verify-native.py")]
tests = ["dashboard-session-page-final-laws", "test", "--locked", "-p", "semio-framework-repo-dashboard-terminal-laws", "--lib"]
subprocess.run(runner + tests, check=True)
args = ["dashboard-session-page-final-bind", "build", "--locked", "-p", "semio-framework-repo-dashboard", "--bin", "semio"]
subprocess.run(runner + args, check=True)
verify()
binary = generated / "entry/debug/semio"
sha = digested(binary)
frozen = generated / "cs" / f"dashboard-page-{sha[:12]}" / "semio"
frozen.parent.mkdir(parents=True, exist_ok=True)
if not frozen.exists():
    shutil.copy2(binary, frozen)
assert digested(frozen) == sha
receipt = {
    "profile": "dev", "executable": str(frozen), "sha256": sha,
    "source": "live-materials", "rosterSha256": digested(materials_path),
    "materials": expected,
}
(generated / "routes/dashboard-session-page-candidate.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(frozen)
