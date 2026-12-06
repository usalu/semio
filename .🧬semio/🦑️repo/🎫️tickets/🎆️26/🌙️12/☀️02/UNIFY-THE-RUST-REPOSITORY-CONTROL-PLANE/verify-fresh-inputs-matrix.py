"""🧪️ Compares the ordinary fresh Inputs route on isolated, authenticated Graphs."""
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
volume, bun, dependencies, native, retained = (Path(value).resolve(strict=True) for value in sys.argv[1:])
materials = [ticket / name for name in (
    "native-fresh-semiograph-owner-materials.txt",
    "native-fresh-inputs-bootstrap-materials.txt",
)]
paths = set().union(*(path.read_text().splitlines() for path in materials))
chosen = {name: hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in paths}

def run(language, mode, mutation, executable, implementation):
    prefix = os.environ.get("SEMIO_PROOF_MATRIX_LABEL","fresh-matrix")
    assert re.fullmatch(r"[a-z0-9-]+", prefix)
    label = "-".join((prefix, language, mode, implementation))
    environment = {**os.environ,
        "SEMIO_PROOF_NATIVE_REPO": str(executable),
        "SEMIO_PROOF_AUTHORED_EXPECT": implementation,
        "SEMIO_PROOF_AUTHORED_LANGUAGE": language,
        "SEMIO_PROOF_AUTHORED_PRECISION": mode,
        "SEMIO_PROOF_AUTHORED_MUTATION": "1" if mutation else "0",
        "SEMIO_PROOF_AUTHORED_DIRECT": "0",
        "SEMIO_PROOF_GRAPH_REPORT_LABEL": label,
    }
    command = [sys.executable, ticket / "verify-physical-graph-suites.py", volume, bun, dependencies, "fresh-owner"]
    with (generated / (label + "-launch.log")).open("w") as log:
        process = subprocess.run(command, env=environment, stdout=log, stderr=subprocess.STDOUT, timeout=250)
    observed = json.loads((generated / ("physical-graph-" + label + "-inputs.json")).read_bytes())
    for name in chosen.keys() & observed.keys():
        assert chosen[name] == observed[name], name
    assert process.returncode == 0, label
    report = generated / ("physical-graph-" + label + ".log")
    if mode == "invalid":
        print(json.dumps({"case": label, "refused": True}), flush=True)
        return None
    outcome = next(json.loads(line) for line in report.read_text().splitlines() if line.startswith('{"language":'))
    retired = json.loads(report.with_name(report.stem + "-retirement.log").read_bytes())
    assert retired["retired"], label
    print(json.dumps({
        "case": label, "elapsedMilliseconds": outcome["elapsedMs"],
        "sha256": hashlib.sha256(outcome["stdout"].encode()).hexdigest(),
        "retired": retired["retired"],
    }), flush=True)
    return outcome["stdout"]

assert run("en", "absent", False, native, "native") == run("en", "authored", False, retained, "retained")
assert run("de", "authored", True, native, "native") == run("de", "authored", True, retained, "retained")
run("en", "invalid", False, native, "native")
