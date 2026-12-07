"""🛰️ Compare immutable worker revisions on the same captured resident handoff."""

import argparse
import hashlib
import json
from pathlib import Path
import os
import statistics
import subprocess
import sys
import time

root = next(path for path in Path(__file__).resolve().parents if (path / "Cargo.toml").is_file())
build = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
worker = json.loads((build / "🕸️graph/🔍️projection/📡️worker/🔣️.json").read_bytes())["definitions"]["Worker"]["const"]
parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("before", type=Path)
parser.add_argument("after", type=Path)
parser.add_argument("--rounds", type=int, choices=range(1, 11), default=1)
parser.add_argument("--expected-document-sha256", help="Digest of the independently qualified newline-terminated document")
args = parser.parse_args()
source, before, after = args.source, args.before, args.after
raw = source.read_bytes()
slice_digest = hashlib.sha256(raw).hexdigest()
selection = json.loads(raw)["graph"]["admission"]["selection"]
assert selection["kind"] == "tasks" and selection["excludeDependencies"] and len(selection["tasks"]) == 1
task = selection["tasks"][0]
target = ":".join(task[field] for field in ("project", "target", "configuration") if field in task)
header = json.dumps({
    "version": 1,
    "operation": "resident-task-inputs",
    "target": target,
    "hash": slice_digest,
    "size": len(raw),
}, separators=(",", ":")).encode()
request = header[:-1] + b',"slice":' + raw + b"}"
expected = None
times = {"before": [], "after": []}
cpu_times = {"before": [], "after": []}
pair = [("before", before), ("after", after)]
sequence = []
for iteration in range(args.rounds):
    order = pair if iteration % 2 == 0 else pair[::-1]
    sequence.extend(order + order[::-1])
for label, binary in sequence:
    cpu_before = os.times()
    start = time.monotonic()
    run = subprocess.run([binary, worker["argument"]], input=request, capture_output=True, timeout=100)
    elapsed = (time.monotonic() - start) * 1000
    assert run.returncode == 0 and not run.stderr, run
    cpu_after = os.times()
    cpu_ms = round(1000 * (cpu_after.children_user + cpu_after.children_system - cpu_before.children_user - cpu_before.children_system), 2)
    cpu_times[label].append(cpu_ms)
    document = json.loads(run.stdout)["document"].encode()
    if expected is None:
        expected = document
    assert document == expected and not document.endswith(b"\n")
    times[label].append(round(elapsed, 2))
    print(json.dumps({"phase": label, "elapsedMs": round(elapsed, 2), "outputBytes": len(document)}), flush=True)
document_digest = hashlib.sha256(expected + b"\n").hexdigest()
if args.expected_document_sha256 is not None and document_digest != args.expected_document_sha256:
    raise SystemExit(f"Document digest differs: {document_digest}")
print(json.dumps({
    "inputBytes": len(raw), "sliceSha256": slice_digest,
    "documentSha256": document_digest,
    "beforeMs": times["before"], "afterMs": times["after"],
    "childCpuMs": cpu_times,
    "medianBeforeMs": statistics.median(times["before"]),
    "medianAfterMs": statistics.median(times["after"]),
}), flush=True)
