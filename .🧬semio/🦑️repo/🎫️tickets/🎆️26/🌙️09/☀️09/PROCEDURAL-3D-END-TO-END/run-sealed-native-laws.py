"""🧪 Run the native geometry and application laws against one verified compiler input."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
seal = json.loads((generated / "compiler-input-seal.json").read_text())
manifest_hash = hashlib.sha256((generated / "compiler-input-sha256.json").read_bytes()).hexdigest()
if manifest_hash != seal["manifestSha256"] or not seal["readOnly"]:
    raise RuntimeError("Invalid compiler input seal")
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_NATIVE_SOURCE_ROOT=seal["sourceRoot"])
tests = [
    ("recorded-math-resume", ["--recorded-math-resume-laws"]),
    ("flow-capacity", ["--flow-evaluation-capacity-law", "--lib", "completed_evaluation_keys_release_capacity_for_later_invocations"]),
    ("mesh-transport", ["--test", "mesh_session"]),
    ("capture-close", ["--test", "capture_close"]),
    ("brep-tessellation", ["--brep-tessellation-laws", "--lib"]),
    ("arena-cold", ["--brep-arena-laws", "--lib", "only_an_unallocated_arena_can_retire_without_work"]),
    ("history-index", ["--history-index-laws", "--lib"]),
]
if sys.argv[1] == "app":
    suites = ["viewer", "viewer-eval-chain", "viewer-preview-eval", "editor-modes", "editor-structure", "editor-commands", "editor-unit", "editor-surface"]
    tests = [("generation3d-app-laws", ["--generation3d-app-laws", "--no-fail-fast", *[argument for suffix in suites for argument in ["--test", "generation3d-app-laws-" + suffix]]])]
elif sys.argv[1] != "geometry":
    raise ValueError("Unknown native law group")
failures = []
for name, arguments in tests:
    with (generated / ("sealed-" + name + ".log")).open("w") as log:
        run = subprocess.run([sys.executable, ticket/"run-native-session-tests.py", *arguments, "--", "--test-threads=1"], env=environment, stdout=log, stderr=subprocess.STDOUT)
    print(name, run.returncode, flush=True)
    if run.returncode:
        failures.append(name)
sys.exit(bool(failures))
