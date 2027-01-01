"""🪟 Continues the current official site once its outcome is known."""
from pathlib import Path
import re
import subprocess
import sys
import time

prior, descriptor, snapshot, cache = map(Path, sys.argv[1:5])
cut, label = sys.argv[5:7]
if not re.fullmatch(r"[a-f0-9]{64}", cut):
    raise SystemExit("Require the exact Raster cut")
deadline = time.monotonic() + 1800
observed = None
next_report = time.monotonic() + 60
reuse = False
print("Waiting for the current site attempt before starting the frozen frontend proof", flush=True)
while time.monotonic() < deadline:
    facts = prior.stat()
    identity = facts.st_size, facts.st_mtime_ns
    if identity != observed:
        observed = identity
        now = time.monotonic()
        deadline = now + 1800
        if now >= next_report:
            print("The official Raster site build is still active", flush=True)
            next_report = now + 60
        lines = prior.read_text(encoding="utf-8", errors="replace").splitlines()
        native_complete = any(line == '[script] {"owner":"workspace-root","command":"dev","stage":"complete"}' for line in lines)
        if native_complete and f"Frozen browser frontend compiled from {cut}" in lines:
            reuse = True
            break
        owner = next((match[1] for line in lines[:8] if (match := re.match(r"^Run (\S+): output and log ", line))), None)
        if owner and any(re.match(rf"^Run {re.escape(owner)} ended with exit code [0-9]+:", line) for line in lines[-12:]):
            break
    time.sleep(8)
else:
    raise SystemExit("The current Raster site has provided no output within the inactivity window")

script = Path(__file__).with_name("prepare-raster-browser-proof.py")
command = ["repo", "tools", "exec", "--light", "python", "--", script, descriptor, snapshot, cache, cut, label]
print("Verifying the existing frozen site" if reuse else "Starting the official frozen site build", flush=True)
subprocess.run([*map(str, command), *([str(prior)] if reuse else [])], check=True)
