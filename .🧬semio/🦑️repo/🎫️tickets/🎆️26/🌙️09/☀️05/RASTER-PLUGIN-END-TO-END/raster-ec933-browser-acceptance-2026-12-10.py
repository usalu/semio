from pathlib import Path
import json
import os
import subprocess
import time

root = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END")
runs = Path(".cache/f/runs")
launcher = runs / "20261210T174413356Z-28584-0ripyu"
initial_viewer = runs / "20261210T180336655Z-82846-dt6zy8"
port = int(os.environ.get("RASTER_STANDARD_PORT", "6162"))
url = f"http://127.0.0.1:{port}/?plugin=raster&renderer=wgpu&example=demo"

def receipt(run):
    return json.loads((run / "run.json").read_text())

def check_program(runtime, script, arguments=(), **settings):
    print("Raster browser check starting", script, flush=True)
    env = {**os.environ, "SEMIO_HOST_CAPACITY": "off", **settings}
    result = subprocess.run(["repo", "tools", "exec", "--light", runtime, "--", str(root / script), *arguments], env=env)
    print("Raster browser check exited", script, result.returncode, flush=True)
    return result.returncode

if port != 6162:
    if check_program("python", "raster-ec933-viewer-watch-2026-12-10.py"):
        raise SystemExit("Fresh Viewer verification failed; inspect its exact result")
else:
    print("Waiting for the existing fresh Raster Viewer attestation and test", flush=True)
    while receipt(initial_viewer)["state"] == "running":
        if receipt(launcher)["state"] != "running":
            raise SystemExit("Standard Raster launcher stopped before browser tests")
        time.sleep(4)

    initial = receipt(initial_viewer)
    if initial.get("exitCode") != 0:
        if "standard Raster readiness timed out" not in (initial_viewer / "output.log").read_text():
            raise SystemExit("The existing Viewer run failed; inspect its exact result")
        if check_program("python", "raster-ec933-viewer-watch-2026-12-10.py"):
            raise SystemExit("Fresh Viewer rearm failed; inspect its exact result")
print("Traced Viewer verification completed", flush=True)

checks = [
    ("wgpu-raster-viewer-smoke-2026-12-10.ts", {"RASTER_WGPU_VIEWER_EDITED":"1", "RASTER_WGPU_VIEWER_TRANSFER_TRACE":"0"}),
    ("raster-wgpu-transfer-launch-2026-12-10.ts", {}),
    ("wgpu-close-transport-probe-2026-12-10.ts", {"RASTER_WGPU_CLOSE_TIMEOUT_MS":"90000", "RASTER_WGPU_CLOSE_GATE_DIAGNOSTICS":"1"}),
]
results = {script: check_program("bun", script, (url,), **settings) for script, settings in checks}
print("RASTER_FRESH_BROWSER_CHECKS", json.dumps(results), flush=True)
raise SystemExit(any(results.values()))
