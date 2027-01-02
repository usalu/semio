"""🛑 Retire only the previous Draw promotion waiter once its stricter replacement is live."""
import json
import os
from pathlib import Path
import signal
import subprocess

workspace = Path.cwd()
ticket = Path(__file__).resolve().parent
runs = workspace / ".cache" / "f" / "runs"
old = runs / "20270101T105422746Z-16371-xvrldz"
new = runs / "20270101T151652699Z-80002-40bv5f"
acceptance = runs / "20270101T105407042Z-14615-tsio5o"
generated = ticket / "🗑️generated"
assert not (generated / "r0548" / "semio-release.json").exists()
assert not (generated / "r0548-promoting.json").exists()
for entry, pid in [(old, 16371), (new, 80002), (acceptance, 14615)]:
    receipt = json.loads((entry / "run.json").read_text())
    assert receipt["pid"] == pid and receipt["state"] == "running"
assert "and crop verification 20270101T151432363Z-38710-8riv1n" in (new / "output.log").read_text()
assert (old / "output.log").read_text().splitlines()[-1].endswith("Waiting for Draw browser acceptance 20270101T105407042Z-14615-tsio5o")
script = str(ticket / "promote-accepted-draw-dec30.py")
for pid, parent in [(16458, 16371), (80005, 80002)]:
    listed = subprocess.check_output(["ps", "-p", str(pid), "-o", "ppid=,command="], text=True).strip()
    assert listed.startswith(f"{parent} ") and listed.endswith(f" -B {script} --watch-acceptance")
os.kill(16458, signal.SIGTERM)
print("Retired the superseded Draw promotion waiter after verifying its replacement")
