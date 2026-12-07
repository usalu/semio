"""⏱ Estimate the final Cargo binary phase from completed local release logs."""
from pathlib import Path
import json
import re
import statistics
import sys

def observed(log):
    tick = 0
    library = binary = None
    for line in log.open(errors="replace"):
        beat = re.search(r"^\[artifact-rust:[^\]]+\] still running after (\d+) s", line)
        if beat:
            tick = int(beat[1])
        elif line.startswith('{"reason":"compiler-artifact"'):
            row = json.loads(line)
            target = row["target"]
            if row["profile"]["opt_level"] == "0":
                continue
            if target["name"] == "semio_framework_repo_cli" and target["kind"] == ["lib"]:
                library = tick
            if library is not None and target["name"] == "repo" and target["kind"] == ["bin"]:
                binary = tick
                break
    return library, binary, tick

current = Path(sys.argv[1])
a, b, tick = observed(current)
samples = {}
for log in sorted(current.parent.glob("*release*.log")):
    if log == current:
        continue
    start, finish, _ = observed(log)
    if start and finish and finish > start:
        samples[log.name] = finish - start
if a is None or not samples:
    raise SystemExit("Missing comparable library or binary records")
print(json.dumps({"historicalSeconds": samples, "medianSeconds": statistics.median(samples.values()),
                  "currentObservedSeconds": (b if b is not None else tick) - a,
                  "currentBinaryEmitted": b is not None}, indent=2))
