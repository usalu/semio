"""📏 Sample the actual process tree of an already authorized focused frontend build."""
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ticket = Path(__file__).resolve().parent
mode = sys.argv[1]
assert mode in ("--link-only", "--refresh-cli", "--generate-only")
marker = "prepare-cargo-test-file-current-frontend.py " + mode
out = ticket / "🗑️generated/routes" / ("focus-" + mode[2:] + "-process-tree.jsonl")
deadline = time.monotonic() + 2400
root = None
peak = {}
started = time.monotonic()
with out.open("x") as stream:
    while time.monotonic() < deadline:
        lines = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,rss=,command="], text=True).splitlines()
        rows = {}
        for line in lines:
            fields = line.split(None, 3)
            if len(fields) == 4:
                pid, parent, rss = map(int, fields[:3])
                rows[pid] = parent, rss, fields[3]
        if root is None:
            matches = [pid for pid, row in rows.items()
                       if marker in row[2] and "bin/python" in row[2].split(" ", 1)[0]]
            assert len(matches) <= 1, matches
            if matches:
                root, = matches
        if root is not None and root not in rows:
            break
        if root is None:
            time.sleep(0.5)
            continue
        tree = {root}
        while (descendants := tree | {pid for pid, row in rows.items() if row[0] in tree}) != tree:
            tree = descendants
        sampled = []
        phase = None
        for pid in sorted(tree):
            parent, rss, command = rows[pid]
            tool = Path(command.split(" ", 1)[0]).name
            crate = re.search(r"--crate-name(?:=| )([^ ]+)", command)
            sampled.append({"pid": pid, "parent": parent, "tool": tool, "rssKiB": rss})
            if tool == "rustc" and crate is not None:
                phase = crate.group(1)
            elif tool == "generate" and phase is None:
                phase = "generate"
        if phase is not None:
            total = sum(row["rssKiB"] for row in sampled)
            peak[phase] = max(peak.get(phase, 0), total)
            print(json.dumps({"seconds": round(time.monotonic() - started, 3), "phase": phase,
                              "totalRssKiB": total, "processes": sampled}), file=stream, flush=True)
        time.sleep(0.2 if phase is not None else 0.5)
    print(json.dumps({"root": root, "peakProcessTreeRssKiB": peak}), file=stream, flush=True)
print(json.dumps({"root": root, "peakProcessTreeRssKiB": peak, "receipt": str(out)}), flush=True)
