"""🪢 Runs public current Graph reads under one actually issued native capacity grant."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
mode = sys.argv[1]
assert mode in ("marked-predecessor", "candidate")
holder, subject, volume, bun, dependencies, sdk = (Path(value).resolve(strict=True) for value in sys.argv[2:])
initializer = generated / "capacity-lock-actor"


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


actors = {str(path): digest(path) for path in (holder, subject, initializer)}
label = "borrowed-current-" + mode
driver = ticket / "verify-physical-graph-suites.py"
private = Path(tempfile.mkdtemp(prefix="borrow-graph-", dir=generated))
gate = private / "gate"
subprocess.run([initializer, "--init", gate], check=True)
identity = (gate / "ledger.version").read_bytes()
assert identity == b"repo-capacity-ledger-v1\n"
skip = ("SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_SCHEDULED_JOB", "SEMIO_SCHEDULER_DIRECTORY")
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in skip}
env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate), SEMIO_SCHEDULER_DIRECTORY=str(private / "scheduler"),
           SEMIO_PROOF_NATIVE_REPO=str(subject), SEMIO_PROOF_NATIVE_CURRENT_PROJECT_INGRESS="1",
           SEMIO_PROOF_NATIVE_BORROWED_CURRENT=mode, SEMIO_PROOF_GRAPH_REPORT_LABEL=label, SEMIO_PROOF_NATIVE_CURRENT_SDK=str(sdk))
prefix = [holder, "--repo", checkout, "--lang=en"]
command = [*prefix, "capacity", "run", "--memory=768", "--jobs=1", "--",
           *prefix, "tools", "exec", "--light", "python", "--",
           driver, volume, bun, dependencies, "current-capture"]
outer_log = generated / "routes" / (label + ".log")
with outer_log.open("wb") as stream:
    process = subprocess.Popen(command, cwd=checkout, env=env, stdout=stream, stderr=subprocess.STDOUT)
    try:
        exit_code = process.wait(330)
    except subprocess.TimeoutExpired:
        process.send_signal(signal.SIGINT)
        exit_code = process.wait(30)
assert (gate / "ledger.version").read_bytes() == identity
assert not list((gate / "grants").glob("*.json")), outer_log
assert not list((gate / "queue").glob("*.json")), outer_log
shutil.rmtree(private)
assert exit_code == 0, outer_log
report = generated / ("physical-graph-" + label + ".log")
source = report.with_name(report.stem + "-inputs.json")
assert actors == {str(path): digest(path) for path in (holder, subject, initializer)}
receipt = {"mode": mode, "actors": actors, "markedGateRetired": True, "fixtureSha256": digest(report),
           "fixtureSourceSha256": digest(source), "outerLogSha256": digest(outer_log)}
(generated / "routes" / (label + ".json")).write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(receipt, ensure_ascii=False))
