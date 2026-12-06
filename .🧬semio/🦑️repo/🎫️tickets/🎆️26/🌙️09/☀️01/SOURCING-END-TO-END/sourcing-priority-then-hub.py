import hashlib
import os
from pathlib import Path
import socket
import subprocess
import sys

generated = Path(__file__).resolve().parent / "🗑️generated"
old_owner = "13137"
previous = (13137, 13138, 13139, 13151, 13211, 13214, 76898, 57020, 57028, 57031)
waiter = generated / "sourcing-after-reserved-hub.py"
waiter_sha256 = "43543715b0e23b3edb11bdde178eb874e8d491369f1da9f70a5bb4f4f57e7726"
priority = generated / "sourcing-priority"
stages = [
    generated / "sourcing-descriptor-publication-retry.exit",
    generated / "sourcing-activation-after-descriptor-publication.exit",
    generated / "sourcing-browser-after-descriptor-publication.exit",
    generated / "functional-journeys-after-descriptor-publication" / "runner.exit",
]


def verify_old_hub_drained():
    if (generated / "presence-live.pid").read_text().strip() != old_owner:
        raise RuntimeError("Prior Hub marker changed")
    if int((generated / "presence-live.exit").read_text()) != 143:
        raise RuntimeError("Prior Hub shell did not acknowledge the controlled stop")
    for pid in previous:
        result = subprocess.run(["ps", "-p", str(pid), "-o", "stat="], capture_output=True, text=True, check=False)
        if result.stdout.strip():
            raise RuntimeError("A prior owner PID remains present")
        if result.returncode != 1:
            raise RuntimeError("Prior owner drain could not be verified")
    with socket.socket() as check:
        check.settimeout(1)
        if check.connect_ex(("127.0.0.1", 8789)) == 0:
            raise RuntimeError("A Hub listener already owns the expected port")


verify_old_hub_drained()
if hashlib.sha256(waiter.read_bytes()).hexdigest() != waiter_sha256:
    raise RuntimeError("The reviewed Sourcing waiter changed")
if any(path.exists() for path in stages):
    raise RuntimeError("Sourcing stage output already exists")

with priority.with_suffix(".log").open("xb") as log:
    process = subprocess.Popen([sys.executable, str(waiter)], stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    with priority.with_suffix(".pid").open("x") as marker:
        marker.write(f"{process.pid}\n")
    status = process.wait()
with priority.with_suffix(".exit").open("x") as receipt:
    receipt.write(f"{status}\n")

terminal = [int(path.read_text()) for path in stages if path.is_file()]
if not terminal or terminal[-1] != status or any(terminal[:-1]) or (status == 0 and len(terminal) != len(stages)):
    raise RuntimeError("Sourcing process did not publish an authenticated terminal stage")
verify_old_hub_drained()
env = dict(os.environ, S_PRESENCE_HUB_MEMORY_MB="4096")
restart = [sys.executable, str(generated / "restart-failed-hub.py"), old_owner, "2026-12-05-2228-sourcing-priority"]
subprocess.run(restart, env=env, check=True)
