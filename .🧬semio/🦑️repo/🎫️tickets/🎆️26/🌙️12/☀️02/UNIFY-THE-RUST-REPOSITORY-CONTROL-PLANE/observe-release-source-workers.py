"""🔎 Observe physical prior-generation Rust workers beneath one live POSIX release owner."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

log, owner, worker = Path(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3]).resolve()
deadline = time.monotonic() + 300
seen = set()
while time.monotonic() < deadline:
    try:
        os.kill(owner, 0)
    except ProcessLookupError:
        break
    with log.open("rb") as stream:
        stream.seek(max(0, os.fstat(stream.fileno()).st_size - 24576))
        active = b'"resource":"repo:release-source"' in stream.read()
    if not active:
        time.sleep(1)
        continue
    process_list = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], encoding="utf-8")
    fields = (line.strip().split(None, 2) for line in process_list.splitlines())
    processes = {int(pid): (int(parent), command) for pid, parent, command in (row for row in fields if len(row) == 3)}
    for pid, (parent, arguments) in processes.items():
        if pid in seen or arguments != f"{worker} --inventory-source-digests-v1":
            continue
        ancestors = []
        while parent in processes and parent not in ancestors:
            ancestors.append(parent)
            if parent == owner:
                seen.add(pid)
                if len(seen) <= 4:
                    print(json.dumps({"pid": pid, "owner": owner, "ancestors": ancestors, "generation": worker.parent.name}), flush=True)
                break
            parent = processes[parent][0]
    time.sleep(.13)
print(json.dumps({"observedDistinctWorkers": len(seen), "owner": owner, "completed": time.monotonic() < deadline}), flush=True)
raise SystemExit(0 if seen else 1)
