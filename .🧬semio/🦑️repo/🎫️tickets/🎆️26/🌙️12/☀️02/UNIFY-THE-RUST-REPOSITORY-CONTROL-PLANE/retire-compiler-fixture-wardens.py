"""🛑 Retire orphan wardens and their collector processes from completed compiler fixtures."""
from pathlib import Path
import os
import re
import signal
import subprocess

generated = Path(__file__).resolve().parent / "🗑️generated"
drivers = ("verify-scoped-native-compiler.py", "verify-scoped-supplemental-growth.py", "verify-compiler-growth-physical.py")
def processes():
    text = subprocess.check_output(["ps", "-axo", "pid,ppid,command"], text=True)
    return {int(pid): (int(parent), command) for pid, parent, command in
            (row.strip().split(None, 2) for row in text.splitlines()[1:])}

rows = processes()
if any(any(token.endswith("/" + name) for name in drivers for token in cmd.split()) for _, cmd in rows.values()):
    raise SystemExit("Compiler qualification is still running")
retired = []
for pid, (parent, command) in rows.items():
    if parent != 1 or "host-capacity/🛡️warden/⌨️main/🟦️.ts" not in command:
        continue
    full = subprocess.run(["ps", "eww", "-p", str(pid), "-o", "command="], capture_output=True, text=True).stdout
    match = re.search(r"(?:^| )SEMIO_HOST_CAPACITY_DIRECTORY=([^ ]+)", full)
    if not match:
        continue
    path = Path(match[1])
    if not path.is_relative_to(generated) or path.name != "gate":
        continue
    parts = path.relative_to(generated).parts
    if not parts[0].startswith(("compiler-growth-", "scoped-compile-")):
        continue
    pending = [pid]
    selected = []
    while pending:
        owner = pending.pop()
        selected.append(owner)
        pending.extend(child for child, (ppid, _) in rows.items() if ppid == owner)
    for child in reversed(selected):
        if processes().get(child) == rows[child]:
            try:
                os.kill(child, signal.SIGTERM)
            except ProcessLookupError:
                pass
    retired.append((pid, len(selected)))
print(retired)
