"""⏱️ Rotate actual native startup subjects and retain comparable bounded observations."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

subjects = {name: Path(path).resolve(strict=True) for name, path in zip(("launcher", "generation", "frozen"), sys.argv[1:4])}
commands = {"help": ["--lang=en", "--help"], "version": ["--version"], "mcp-dry-run": ["--lang=en", "mcp", "--dry-run"]}
digest = lambda data: hashlib.sha256(data).hexdigest()
before = {name: digest(path.read_bytes()) for name, path in subjects.items()}
rows = []
env = dict(os.environ, SEMIO_LANGUAGE="en")
env.pop("SEMIO_REPO_PROFILE", None)
for iteration in range(7):
    for command, args in commands.items():
        order = list(subjects)[iteration % 3:] + list(subjects)[:iteration % 3]
        for name in order:
            start = time.monotonic_ns()
            result = subprocess.run([subjects[name], *args], env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=15)
            elapsed = (time.monotonic_ns() - start) / 1e6
            rows.append({"iteration": iteration, "command": command, "subject": name, "ms": elapsed,
                         "exit": result.returncode, "stdoutSha256": digest(result.stdout), "stderrSha256": digest(result.stderr)})
profiles = []
for command, args in commands.items():
    for name, path in subjects.items():
        result = subprocess.run([path, *args], env=dict(env, SEMIO_REPO_PROFILE="1"), stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=15)
        profiles.append({"command": command, "subject": name, "exit": result.returncode, "stderr": result.stderr.decode(errors="replace")[-6000:]})
after = {name: digest(path.read_bytes()) for name, path in subjects.items()}
assert before == after, "subject bytes changed"
if len(subjects)!=3 or not all(row["exit"]==0 for row in [*rows,*profiles]):
    raise SystemExit("All three subjects and successful public command exits required")
medians={name:{command:statistics.median(row["ms"] for row in rows if row["command"]==command and row["subject"]==name) for command in commands} for name in subjects}
print(json.dumps({"medianMs":medians,"subjects": {name: {"path": str(path), "sha256": before[name]} for name, path in subjects.items()},
                  "rows": rows, "profiles": profiles}, indent=2))
