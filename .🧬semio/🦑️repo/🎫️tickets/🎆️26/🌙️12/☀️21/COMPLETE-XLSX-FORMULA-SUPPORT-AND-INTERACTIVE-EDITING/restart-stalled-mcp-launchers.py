"""Retire the diagnosed same-supervisor duplicate startup sessions after the repo fix."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys

status = json.load(sys.stdin)
expected = {51443, 51446, 51449}
keepers = {58453, 77136}
by_pid = {row["pid"]: row for row in status["grants"]}
assert expected | keepers <= by_pid.keys()
primary = by_pid[58453]
assert primary["label"] == "root:dev mcp stdio" and primary["servingSinceMs"]
assert by_pid[77136]["label"] == "root:dev playground stdio-xlsx"
now = status["host"]["atMs"]
def process_table(pids):
    output = subprocess.check_output(
        ["ps", "-ww", "-o", "pid=,ppid=,command=", "-p", ",".join(map(str, pids))],
        text=True,
    )
    rows = {}
    for row in output.splitlines():
        pid, parent, command = row.split(maxsplit=2)
        rows[int(pid)] = (int(parent), command)
    assert pids <= rows.keys()
    return rows

living = process_table(expected | keepers)
wrappers = process_table({living[pid][0] for pid in expected | {58453}})
main_parent, main_argv = living[58453]
supervisor, main_wrapper_argv = wrappers[main_parent]
assert supervisor > 1 and "dev mcp stdio os --catalog" in main_argv
for pid in expected:
    grant = by_pid[pid]
    parent, argv = living[pid]
    assert wrappers[parent] == (supervisor, main_wrapper_argv)
    assert argv == main_argv
    assert grant["label"] == primary["label"] and grant["session"] == primary["session"]
    assert grant["checkout"] == primary["checkout"] == str(Path.cwd())
    assert grant["startMs"] > primary["servingSinceMs"] and now - grant["startMs"] >= 120_000
    assert not grant.get("servingSinceMs")
if "--apply" in sys.argv[1:]:
    for pid in sorted(expected):
        os.kill(pid, signal.SIGTERM)
print(json.dumps({"retired" if "--apply" in sys.argv[1:] else "wouldRetire": sorted(expected),
                  "preserved": sorted(keepers), "fromCapacitySampleMs": now}, indent=2))
