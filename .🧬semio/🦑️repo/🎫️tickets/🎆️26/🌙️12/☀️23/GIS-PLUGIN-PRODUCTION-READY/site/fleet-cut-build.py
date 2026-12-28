"""🚚️ Submit a managed build immediately after an authentic local replica cut."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

worker = sys.argv[1] if len(sys.argv) > 1 else "any"
options = sys.argv[2:]
wait_ready = "--wait-ready" in options
options = [option for option in options if option != "--wait-ready"]
if wait_ready and worker == "any":
    raise SystemExit("Waiting for readiness requires a named worker")

cut = Path(".cache/f/replica-cut.json")
deadline = time.monotonic() + (900 if wait_ready else 180)
ready = not wait_ready
next_probe = 0.0
while time.monotonic() < deadline:
    if wait_ready and time.monotonic() >= next_probe:
        was_ready = ready
        try:
            probe = subprocess.run(["repo", "fleet", "why-not-ready", worker], capture_output=True, text=True, timeout=15)
            ready = probe.returncode == 0
            if ready != was_ready:
                print((probe.stdout or probe.stderr).strip(), flush=True)
        except subprocess.TimeoutExpired:
            ready = False
        next_probe = time.monotonic() + 10
    try:
        witness = json.loads(cut.read_text())
        age = time.time() - witness["wallMs"] / 1000
        if ready and witness["origin"] == "g1-m07" and 0 <= age < 19:
            break
    except (OSError, KeyError, ValueError):
        pass
    time.sleep(0.5)
else:
    raise SystemExit("No fresh local replica cut coincided with worker readiness")
output = str(Path(__file__).resolve().parent.parent / "🗑️generated/site/fleet-cut-build")
argv = ["repo", "fleet", "run", f"--on={worker}", "--seconds=3000"]
if options == ["graph"]:
    argv += ["graph", "--graph-policy=fresh", "--json"]
elif options in ([], ["gis"], ["gis-worker-lock"]):
    packages = "semio-hub-gis-component" if options else "semio-hub-gis-component,semio-hub-stdio-component"
    argv += ["--memory=3072", "cargo", "build", "--configuration=release", "--target=wasm32-wasip2",
             f"--packages={packages}", f"--output={output}"]
    if options == ["gis-worker-lock"]:
        argv.append("--worker-verify-lock")
    argv += ["--", "🌎️hub"]
else:
    raise SystemExit("Expected a worker and optional graph, gis or gis-worker-lock command")
print(f"Submitting at replica cut age {age:.2f} seconds", flush=True)
os.execvp(argv[0], argv)
