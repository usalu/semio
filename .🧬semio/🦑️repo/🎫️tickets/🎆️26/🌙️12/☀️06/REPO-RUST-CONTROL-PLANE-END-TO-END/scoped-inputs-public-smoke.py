"""📥 Verify the top-level current inputs route against the exact pinned reference."""
from pathlib import Path
import hashlib
import json
import mmap
import os
import subprocess
import sys

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/scoped-task-inputs.json")
pinned = json.loads(fixture.read_text())["live"]
target = ":".join(pinned[field] for field in ("owner", "target", "configuration"))
scoped = "inputs-owner-scoped"
served = "inputs.native-current.ingress-served"
reference = Path(sys.argv[2] if len(sys.argv) > 2 else ".cache/f/runs/20261216T044728719Z-54520-j6ox7s/output.log").read_bytes()
executable = Path(sys.argv[1]).resolve(strict=True)
with executable.open("rb") as binary, mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as image:
    assert image.find(scoped.encode()) >= 0, "Held executable did not contain the scoped current reader"
    binary_digest = hashlib.sha256(image).hexdigest()
    binary_facts = os.fstat(binary.fileno())

def heads():
    rows = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        facts = path.stat()
        rows[branch] = (facts.st_dev, facts.st_ino, facts.st_mtime_ns, hashlib.sha256(path.read_bytes()).hexdigest())
    return rows

environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
for key in ["SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_RUNTIME", "SEMIO_REPO_SEAL",
            "SEMIO_BUILD_REUSE_GRAPH", "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST"]:
    environment.pop(key, None)
before = heads()
assert before["m"][-1] == pinned["head"], "The physically pinned Semio head changed"
assert json.loads(reference) == pinned["expected"], "The independent reference does not match the neutral fixture"
command = [str(executable), "inputs", target, "--tool=semio", "--graph-policy=current"]
try:
    result = subprocess.run(command, env=environment, capture_output=True, timeout=40)
finally:
    assert heads() == before, "A public graph head moved"
    latest = executable.stat()
    assert (latest.st_dev, latest.st_ino, latest.st_mtime_ns, latest.st_size) == (
        binary_facts.st_dev, binary_facts.st_ino, binary_facts.st_mtime_ns, binary_facts.st_size,
    ), "The held executable changed"
diagnostics = result.stderr.decode(errors="replace")
assert result.returncode == 0, (result.returncode, result.stdout, diagnostics)
assert result.stdout == reference, (result.stdout, reference)
profile = [json.loads(line) for line in diagnostics.splitlines() if line.startswith('{"pid":')]
rows = [row for summary in profile for row in summary["rows"]]
assert any(row["phase"] == served for row in rows), diagnostics
assert any(row["phase"] == "inputs.native-current.resource" and row.get("detail") == scoped for row in rows), diagnostics
assert not any(row["phase"] == "door.runtime" and row.get("detail") == "build" for row in rows), diagnostics
print(f"{target}: exact pinned bytes, scoped native ingress, and unchanged public heads.")
print("Executable SHA-256 " + binary_digest)
