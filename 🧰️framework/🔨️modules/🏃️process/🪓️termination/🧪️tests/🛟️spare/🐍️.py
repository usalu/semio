"""🛟️ Independent oracle of the spared rows: reads {"cases":[{rows:[[pid,parent,group,startMs]],spare:[[pid,startMs]]}]} and prints the pids that remain to be ended."""
import json
import sys

def keep(rows, spare):
    kept = {pid for pid, _parent, _group, start in rows for target, want in spare if pid == target and (want <= 0 or start <= 0 or abs(start - want) <= 1500)}
    grown = True
    while grown:
        grown = False
        for pid, parent, _group, _start in rows:
            if pid not in kept and parent in kept:
                kept.add(pid)
                grown = True
    return [pid for pid, *_ in rows if pid not in kept]

cases = json.load(sys.stdin)["cases"]
print(json.dumps([keep(case["rows"], case["spare"]) for case in cases]))
