"""🧹 Retire this ticket's detached test daemons that hold deleted private roots."""
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
volume = Path("/Volumes/semio-input-proof")
lines = subprocess.check_output(["lsof", "-nP", "+f", "--", volume], text=True, timeout=15).splitlines()
stopped = []

def process(pid):
    row = subprocess.run(["ps", "-p", str(pid), "-o", "uid=,ppid=,lstart=,command="], capture_output=True, text=True)
    return row.stdout.strip()

for line in lines:
    match = re.fullmatch(r"\S+\s+(\d+)\s+\S+\s+cwd\s+DIR\s+\S+\s+\S+\s+\S+\s+(.+)", line)
    if not match:
        continue
    pid, root = int(match[1]), Path(match[2])
    if root.parent != volume/"n" or not re.fullmatch(r"gp-[\w-]+|r[A-Za-z0-9]{6}", root.name) or root.exists():
        continue
    before = process(pid)
    parts = before.split(None, 7)
    if len(parts) != 8 or int(parts[0]) != os.getuid() or parts[1] != "1":
        continue
    executable, bound, selected = parts[7].partition(" daemon serve --root ")
    executable = Path(executable.removesuffix(" dashboard"))
    if not bound or selected != str(root) or not executable.is_relative_to(generated) or executable.name not in ("repo","semio"):
        continue
    if not any(re.search(rf"^\S+\s+{pid}\s+.*daemon\.lock$", item) for item in lines):
        continue
    if subprocess.run(["pgrep","-P",str(pid)],capture_output=True).returncode != 1 or process(pid) != before or root.exists():
        continue
    os.kill(pid, signal.SIGTERM)
    stopped.append((pid, before, root.name))
deadline = time.monotonic() + 10
while any(process(pid) == before for pid,before,_ in stopped) and time.monotonic() < deadline:
    time.sleep(.1)
assert all(process(pid) != before for pid,before,_ in stopped), "Private daemon still running"
print(json.dumps({"retired":[{"pid":pid,"fixture":name} for pid,_,name in stopped]}))
