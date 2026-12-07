"""📏 Build and compare the resident endpoint index using one authenticated task graph."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
generated = ticket / "🗑️generated"
routes = generated / "routes"
direct = sys.argv[1:] == ["--direct-graph"]
if sys.argv[1:] and not direct:
    raise SystemExit("Expected --direct-graph")
label = "resident-direct-graph" if direct else "resident-endpoint-index"
previous_name = "resident-endpoint-index" if direct else "resident-input-single-decode"
previous = json.loads((routes / (previous_name + ".json")).read_bytes())

def digest(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def inputs():
    return {path: digest(root / path) for path in previous["inputs"]}

before = inputs()
baseline = Path(previous["binary"])
assert digest(baseline) == previous["sha256"]
subprocess.run([sys.executable, ticket / "verify-native.py", label + "-cli",
                "build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo"], check=True)
assert before == inputs(), "Resident Inputs sources changed during verification"
binary = generated / "entry/debug" / baseline.name
identity = digest(binary)
frozen = generated / "cs" / (("resident-direct-" if direct else "resident-index-") + identity[:12]) / binary.name
frozen.parent.mkdir(exist_ok=True)
if not frozen.exists():
    shutil.copy2(binary, frozen)
assert identity == digest(frozen)
(routes / (label + ".json")).write_text(json.dumps(
    {"binary": str(frozen), "sha256": identity, "inputs": before}, indent=2) + "\n")
if direct:
    with (routes / (label + "-wire.log")).open("w") as output:
        subprocess.run([sys.executable, ticket / "verify-resident-input-worker.py", frozen], stdout=output, check=True)
physical = routes / "resident-inputs-physical-slice.json"
assert digest(physical) == "ffdc6cee4031d418cbbb50f1c24052e689d75fe4b23e8941bab1798254ed937e"
with (routes / (label + "-comparison.log")).open("w") as output:
    subprocess.run([sys.executable, ticket / "compare-resident-input-worker.py", physical,
                    baseline, frozen, "--rounds", "4" if direct else "1",
                    "--expected-document-sha256", "c733d52b2d8ebaf473b8a8ea9222023151f3837aea5aa74e20a7eb0987ed3398"], stdout=output, check=True)
