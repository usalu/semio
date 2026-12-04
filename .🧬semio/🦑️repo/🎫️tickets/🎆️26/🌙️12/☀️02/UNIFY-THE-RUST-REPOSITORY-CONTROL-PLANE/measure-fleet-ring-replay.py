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
for attempt in range(int(runs)):
    now = int(time.time()*1000)
    results = {}
    with tempfile.TemporaryDirectory(prefix="fleet-replay-", dir=scratch) as root:
        for label, runner in (binaries if attempt % 2 == 0 else binaries[::-1]):
            workspace = Path(root) / label
            (workspace / ".cache" / "f").mkdir(parents=True)
            for round_name in ("cold", "warm"):
                start = time.monotonic()
                child = subprocess.run([runner, "--read-fleet", "rates", store, str(now)], input=str(workspace).encode(), capture_output=True, env=environment, timeout=30, check=True)
                duration = round((time.monotonic()-start)*1000, 1)
                frames = [json.loads(line) for line in child.stdout.splitlines()]
                assert frames[-1] == {"type": "complete", "complete": True}, frames[-1]
                totals = {row["origin"]: row["totals"] for row in frames if row["type"] == "origin" and row["totals"] is not None}
                results[label, round_name] = totals
                print(json.dumps({"attempt": attempt, "label": label, "round": round_name, "ms": duration, "sampled": len(totals), "verifiedReuse": sum(row.get("reusedMinuteRing", False) for row in frames)}), flush=True)
    print(json.dumps({"attempt": attempt, "equalCold": results["before", "cold"] == results["after", "cold"], "equalWarm": results["before", "warm"] == results["after", "warm"]}), flush=True)
