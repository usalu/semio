import json
import os
from pathlib import Path
import subprocess
import time

origin = "g1-m17"
checkout = Path.cwd()
local = checkout / ".cache/f"
receipt = Path("/Volumes/semio-store/v1/origins") / origin / "ready.json"
output = Path(__file__).parent / "🗑️generated/fleet-pinned-doctor.log"
stages = {"native", "repo-mcp", "dependencies", "tools", "workspace"}
deadline = time.monotonic() + 45 * 60
last = None

while time.monotonic() < deadline:
    try:
        row = json.loads(receipt.read_text())
        state = json.loads((local / "ready/state.json").read_text())
        os.kill(row["pid"], 0)
    except (OSError, ValueError, KeyError):
        time.sleep(10)
        continue
    stage = (row["state"], row["stage"], row["attempts"])
    if stage != last:
        print(f"{origin} readiness {stage}", flush=True)
        last = stage
    if (row["origin"] == origin and row["ready"] is True
            and stages <= state["stages"].keys()
            and (local / "native-bootstrap.done").is_file()):
        with output.open("x") as log:
            tool = Path.home() / ".local/bin/repo"
            command = [str(tool), "fleet", "run", "--on", origin, "doctor", "--json"]
            print(f"Submitting doctor smoke test to {origin}", flush=True)
            result = subprocess.run(command, cwd=checkout, stdout=log,
                                    stderr=subprocess.STDOUT, check=False)
            print(f"Fleet doctor exit {result.returncode}", flush=True)
        raise SystemExit(result.returncode)
    time.sleep(10)

raise SystemExit("Readiness observation ended before the pinned smoke test was submitted")
