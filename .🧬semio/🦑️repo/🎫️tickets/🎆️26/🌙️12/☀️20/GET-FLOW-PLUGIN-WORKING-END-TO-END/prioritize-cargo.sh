#!/bin/sh
# ⏫️ Gives a waiting build that this session started the top place in the capacity queue: prioritize-cargo.sh <text in its command line>; a build of anyone else is never touched
cd /Users/ueli/Documents/semio || exit 2
id=$(repo capacity status --json 2>/dev/null | python3 -I -c '
import json, os, subprocess, sys
rows = subprocess.run(["ps", "-axwwo", "pid=,ppid=,command="], capture_output=True).stdout.decode("utf8", "replace").splitlines()
table = {int(p): (int(q), c) for p, q, c in (row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3)}
def ours(pid):
    while pid in table and pid > 1:
        if "rust-plugin-loop.sh" in table[pid][1]: return True
        pid = table[pid][0]
    return False
for q in json.load(sys.stdin)["queue"]:
    if ours(q["pid"]) and sys.argv[1] in table[q["pid"]][1]: print(q["id"]); break' "$1")
[ -n "$id" ] && repo scheduler prioritize "$id" --priority=top --language=en 2>&1 | grep -i priority || echo "no waiting request"
