"""🛟 Protect the two owned CAD replay commands during local disk pressure."""
import json
import os
import shutil
import signal
import subprocess
import sys
import time

hub, browser = (int(value) for value in sys.argv[1:3])
commands = {
    hub: sys.argv[3] if len(sys.argv) > 3 else "repo run os-hub-ts:test-authenticated-cad --configuration=release --snapshot=sha256:0270ba17816439609438eac080ddc3f4143c04b84fcddad1d1c82a9f540abbd5",
    browser: "📜️script.ts dev playground cad react prototype --source-cut=e74fb286997464f44acfb3d8fa2d5dd9cfd514050bb5b741589802a10782a6aa",
}
def process(pid):
    row = subprocess.run(["/bin/ps", "-ww", "-o", "lstart=,command=", "-p", str(pid)], text=True, capture_output=True, timeout=5).stdout.strip()
    return row if row.endswith(commands[pid]) else None

owned = {pid: process(pid) for pid in commands}
if not any(owned.values()):
    raise SystemExit("An exact replay owner must be live before monitoring")
floor = 5 * 1024**3 // 2
deadline = time.monotonic() + 1800
last = 0.0
while time.monotonic() < deadline:
    active = [pid for pid, row in owned.items() if row is not None and process(pid) == row]
    if not active:
        break
    available = shutil.disk_usage("/System/Volumes/Data").free
    stamp = time.monotonic()
    if stamp - last >= 20 or available < floor:
        print(json.dumps({"availableBytes": available, "ownedPids": active, "floorBytes": floor}), flush=True)
        last = stamp
    if available < floor:
        for pid in reversed(active):
            if process(pid) == owned[pid]:
                os.kill(pid, signal.SIGINT)
                print(json.dumps({"interrupted": pid, "availableBytes": available}), flush=True)
        break
    time.sleep(3)

