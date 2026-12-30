"""🧭 Summarize the canonical WFC build event log without opening raw compiler artifacts."""
from argparse import ArgumentParser
from collections import Counter, deque
from datetime import datetime
import json
import re
from pathlib import Path

parser = ArgumentParser()
parser.add_argument("log", type=Path)
args = parser.parse_args()
events = Counter()
targets = deque(maxlen=6)
tail = deque(maxlen=5)
errors = deque(maxlen=8)
recovered_errors = deque(maxlen=8)
retries = deque(maxlen=4)
artifacts_since_retry = 0
plans = []
snapshot = None
emitter = None
admission = None
source_configuration = None
native_progress = None
count = 0

with args.log.open(encoding="utf-8") as log:
    for count, raw in enumerate(log, 1):
        if not raw.endswith("\n"):
            continue
        line = raw.rstrip()
        if line.startswith("{"):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("reason") == "compiler-artifact":
                name = row["target"]["name"]
                events["compiler artifact events"] += 1
                artifacts_since_retry += 1
                targets.append(name)
            if row.get("kind") == "descriptor-emitter-prerequisite":
                emitter = row
            if row.get("reason") == "compiler-message":
                message = row["message"]
                if message.get("level") == "error":
                    code = (message.get("code") or {}).get("code", "")
                    errors.append(" ".join((code, message["message"])).strip())
            continue

        tail.append(line[:380])
        cargo_retry = line.startswith("[repo cargo]") and "retrying the command once" in line
        admission_retry = line.startswith("units wait for compiler admission or memory and ended")
        if cargo_retry or admission_retry:
            retries.append(line[:380])
            recovered_errors.extend(errors)
            errors.clear()
            targets.clear()
            artifacts_since_retry = 0
        if line.startswith("[snapshot]"):
            snapshot = line
        if line.startswith("[script] {") and "cargo:artifact-plan:" in line:
            activity = json.loads(line.removeprefix("[script] "))["activity"]
            plan = json.loads(activity["resource"].removeprefix("cargo:artifact-plan:"))
            if plan not in plans:
                plans.append(plan)
        if " · Checking source configuration:" in line:
            source_configuration = line
        if " · Source admitted:" in line:
            admission = line
        if line.startswith("[cargo-provenance] reading build records:"):
            events["provenanceReadEvents"] += 1
        if line.startswith("[native-build]") and "unit(s) processed" in line:
            native_progress = line
        if line.startswith(("error:", "error[", "Internal error:", "SIGINT", "SIGTERM", "[native-build] shutdown:")) or re.search(r"\berror\[E\d+\]:", line) or "complete log:" in line:
            errors.append(line[:600])

print(json.dumps({
    "lines": count,
    "lastWrite": datetime.fromtimestamp(args.log.stat().st_mtime).astimezone().isoformat(timespec="seconds"),
    "snapshot": snapshot,
    "emitter": emitter,
    "admission": admission,
    "sourceConfiguration": source_configuration,
    "nativeProgress": native_progress,
    "plans": plans,
    **events,
    "lastCompilerTargets": list(targets),
    "compilerArtifactsSinceLastRetry": artifacts_since_retry,
    "cargoRetries": list(retries),
    "priorAttemptDiagnostics": list(dict.fromkeys(recovered_errors)),
    "currentAttemptDiagnostics": list(dict.fromkeys(errors)),
    "latestActivity": list(tail),
}, ensure_ascii=False, indent=2))
