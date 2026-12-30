import json
import os
import re
import signal
import subprocess
import time
from pathlib import Path


ticket = Path(__file__).resolve().parent
root = Path.cwd().resolve()
legacy = ticket / "🗑️generated/release-qualification-watch.log"
match = re.search(r"output and log are kept on this machine in (.+?) / Lauf ", legacy.read_text())
if not match:
    raise SystemExit("Previous qualification run record is missing")
record = Path(match[1]) / "run.json"
state = json.loads(record.read_text())
if state.get("pid") != 64275 or state.get("id") != "20261227T030145658Z-64275-8jff9y":
    raise SystemExit("Unexpected previous qualification run")
print("Waiting for the previous qualification watcher to exit", flush=True)
while state["state"] == "running":
    time.sleep(20)
    state = json.loads(record.read_text())
if state.get("exitCode") == 0:
    raise SystemExit("The previous watcher completed")
if state.get("exitCode") in {None, 130, 143}:
    raise SystemExit("The previous watcher stopped without a retryable result")

port = 6081
site = (ticket / "🗑️generated/site").relative_to(root)
listener = subprocess.run(
    ["/usr/sbin/lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"],
    text=True, capture_output=True, timeout=5,
)
if listener.returncode not in {0, 1} or listener.stderr.strip():
    raise SystemExit("Unable to verify the staging port listener")
listening = [int(line[1:]) for line in listener.stdout.splitlines() if line.startswith("p")]
if listening:
    if listening != [57672]:
        raise SystemExit("Staging port belongs to another process")
    actual = subprocess.check_output(["/bin/ps", "-ww", "-o", "command=", "-p", "57672"], text=True).strip()
    if not actual.endswith(f" -m http.server {port} --bind 127.0.0.1 --directory {site}"):
        raise SystemExit("Staging listener no longer serves this ticket")
    os.kill(57672, signal.SIGTERM)
    for _ in range(20):
        if subprocess.run(["/usr/sbin/lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"], stdout=subprocess.DEVNULL).returncode == 1:
            break
        time.sleep(0.1)
    else:
        raise SystemExit("Owned staging listener did not release its port")
print("Starting the replacement qualification watcher", flush=True)
os.execvpe("repo", ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "🐍️qualify-note-release.mjs")], os.environ)
