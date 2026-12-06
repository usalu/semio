"""🔏️ Bind the scoped TypeScript result to its inputs and managed terminal run."""

import hashlib
import json
from pathlib import Path
import re
import sys


def identify_inputs(root, config):
    """📋️ Observe exactly the configured physical root files."""
    data = config.read_bytes()
    options = json.loads(data)
    roots = [Path(name).resolve(strict=True) for name in options["files"]]
    if len(roots) != len(set(roots)):
        raise ValueError("Duplicate physical TypeScript roots")
    files = [
        {"path": str(path.relative_to(root)), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
        for path in roots
    ]
    return {"tsconfigSha256": hashlib.sha256(data).hexdigest(), "rootCount": len(files), "rootFiles": files}


workspace, configuration, observation = [Path(value).resolve() for value in sys.argv[1:4]]
inputs = identify_inputs(workspace, configuration)
if len(sys.argv) == 4:
    observation.write_text(json.dumps(inputs, ensure_ascii=False, indent=2) + "\n")
    sys.exit(0)
if len(sys.argv) != 7:
    raise SystemExit("Pass log, terminal exit code and destination after the initial observation")

log, expected, output = sys.argv[4:]
record = Path(log).read_bytes()
decoded = record.decode()
selected = re.search(r"^Run ([0-9]{8}T[0-9]{9}Z-[0-9]+-[a-zA-Z0-9_-]+):", decoded, re.MULTILINE)
if selected is None:
    raise ValueError("Managed TypeScript run has no identity")
run_id = selected[1]
run_bytes = (workspace / ".cache/f/runs" / run_id / "run.json").read_bytes()
run = json.loads(run_bytes)
if run["id"] != run_id or run.get("finishedAtMs", 0) < run["startedAtMs"] or run.get("exitCode") != int(expected):
    raise ValueError("Managed TypeScript terminal receipt does not agree with the observed exit")

receipt = {
    "version": 1,
    **inputs,
    "exitCode": run["exitCode"],
    "inputsStable": inputs == json.loads(observation.read_bytes()),
    "admitted": "[capacity] admitted command:" in decoded,
    "diagnosticCount": len(re.findall(r"^.*\berror TS[0-9]+:", decoded, re.MULTILINE)),
    "runId": run_id,
    "logSha256": hashlib.sha256(record).hexdigest(),
    "runReceiptSha256": hashlib.sha256(run_bytes).hexdigest(),
}
destination = Path(output)
pending = destination.with_suffix(".pending")
pending.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
pending.replace(destination)
if receipt["exitCode"] != 0 or receipt["diagnosticCount"] != 0 or not receipt["inputsStable"] or not receipt["admitted"]:
    sys.exit(1)
