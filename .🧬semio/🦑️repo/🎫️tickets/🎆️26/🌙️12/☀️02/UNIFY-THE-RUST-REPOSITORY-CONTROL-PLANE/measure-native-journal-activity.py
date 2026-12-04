import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

before, after, store, scratch, runs = sys.argv[1:]
environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_RUN_") and key != "SEMIO_MACHINE_STATE_DIRECTORY"}
binaries = (("before", before), ("after", after))
with tempfile.TemporaryDirectory(prefix="journal-bench-", dir=scratch) as root:
    workspaces = {label: Path(root) / label for label, _ in binaries}
    for workspace in workspaces.values():
        (workspace / ".cache" / "f").mkdir(parents=True)
    for round_number in range(int(runs)):
        now = int(time.time()*1000)
        compared = {}
        for label, runner in (binaries if round_number % 2 == 0 else binaries[::-1]):
            args = [runner, "--read-fleet", "backlog", store, str(now)]
            started = time.monotonic()
            result = subprocess.run(args, input=str(workspaces[label]).encode(), capture_output=True, env=environment, timeout=15)
            duration = (time.monotonic()-started)*1000
            frames = [json.loads(raw) for raw in result.stdout.splitlines()]
            row_frames = [row for row in frames if row.get("type")=="origin"]
            observed = {row["origin"]: row["events"] for row in row_frames}
            compared[label] = observed
            print(json.dumps({"round": round_number, "label": label, "ms": round(duration,1), "sources": len(observed), "events": sum(map(len, observed.values())), "scanned": sum(row.get("scannedSegments",0) for row in row_frames), "reused": sum(row.get("reusedSegments",0) for row in row_frames), "complete": result.returncode==0 and bool(frames and frames[-1].get("complete"))}), flush=True)
        print(json.dumps({"round": round_number, "equal": compared["before"]==compared["after"]}), flush=True)
