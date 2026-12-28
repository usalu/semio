"""🧮️ Start the exact component release when the local governor can fund it."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

snapshot = Path(sys.argv[1])
if not snapshot.is_absolute() or not (snapshot / "🌎️hub" / "Cargo.toml").is_file():
    raise SystemExit("Expected the absolute path of a retained Hub source snapshot")

required = 3072
ready_samples = 0
next_report = 0.0
while ready_samples < 2:
    try:
        result = subprocess.run(
            ["repo", "capacity", "status", "--json"],
            capture_output=True, check=True, text=True, timeout=15,
        )
        status = json.loads(result.stdout)
        evaluation = status["evaluation"]
        reachable = evaluation["reachableMegabytes"]
        headroom = evaluation["headroomMegabytes"]
        warden = status["warden"]
        ready = reachable >= required and not warden["hold"] and not warden["suspended"]
        ready_samples = ready_samples + 1 if ready else 0
        if time.monotonic() >= next_report:
            print(f"Component capacity: {reachable} MiB reachable, {headroom} MiB currently spare", flush=True)
            next_report = time.monotonic() + 60
    except (subprocess.SubprocessError, KeyError, ValueError):
        ready_samples = 0
    if ready_samples < 2:
        time.sleep(10)

print(f"Handing the {required} MiB component request to the managed queue", flush=True)
os.execvp("repo", [
    "repo", "capacity", "run", f"--memory={required}", "--cpu=1", "--",
    "repo", "./📜️script.ts", "components", "describe", "gis", "stdio",
    "--profile", "release", "--facet", "browser", "--snapshot-root", str(snapshot),
])
