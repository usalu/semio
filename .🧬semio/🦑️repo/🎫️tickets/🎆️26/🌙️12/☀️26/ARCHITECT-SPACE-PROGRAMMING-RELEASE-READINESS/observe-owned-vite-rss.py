"""📊️ Samples the built-in Vite child of one owned Programming preparation."""
import json
from pathlib import Path
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
workspace = ticket.parents[6]
run_id = sys.argv[1]
record = workspace / ".cache" / "f" / "runs" / run_id / "run.json"
capture = ticket / "🗑️generated" / f"vite-rss-{run_id}.jsonl"
peak = 0


def read_run():
    return json.loads(record.read_text())


def processes():
    listing = subprocess.check_output(
        ["/bin/ps", "-axo", "pid=,ppid=,rss=,command="],
        text=True,
    )
    for line in listing.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) == 4 and fields[0].isdigit() and fields[2].isdigit():
            yield int(fields[0]), int(fields[1]), int(fields[2]), fields[3]


with capture.open("x") as samples:
    deadline = time.monotonic() + 90 * 60
    while time.monotonic() < deadline:
        run = read_run()
        assert "site programming prepare " in run["command"], run_id
        if run["state"] != "running":
            print(json.dumps({"run": run_id, "state": run["state"], "exitCode": run.get("exitCode"), "peakViteKiB": peak}), flush=True)
            break
        rows = list(processes())
        owned = {run["pid"]}
        while True:
            descendants = owned | {pid for pid, parent, _, _ in rows if parent in owned}
            if descendants == owned:
                break
            owned = descendants
        vite = [(pid, rss) for pid, _, rss, cmd in rows
                if pid in owned and "node_modules/vite/bin/vite.js build " in cmd]
        for pid, rss in vite:
            sample = {"seconds": time.time(), "pid": pid, "rssKiB": rss}
            samples.write(json.dumps(sample) + "\n")
            samples.flush()
            if peak == 0:
                print(json.dumps({"run": run_id, "vitePid": pid}), flush=True)
            peak = max(peak, rss)
        time.sleep(5)
    else:
        print(json.dumps({"run": run_id, "state": "observation-timeout", "peakViteKiB": peak}), flush=True)
