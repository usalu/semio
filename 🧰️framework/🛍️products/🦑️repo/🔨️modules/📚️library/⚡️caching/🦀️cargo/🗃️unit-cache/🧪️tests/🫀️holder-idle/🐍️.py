"""🫀 Independent oracle of the lane holder lease: from the vectors on stdin ({"leases": [...], "tables": [...]}) it prints whether each holder keeps its lane and how many running descendants each process table gives the root.
usage: python3 -I 🐍️.py < vectors.json"""
import json, sys

v = json.load(sys.stdin)


def leased(i):
    return i["activityAgeMs"] < i["idleMilliseconds"] or i["activeDescendants"] > 0


def descendants(t):
    rows = {}
    for line in t["table"].splitlines():
        pid, ppid, state, _ = line.split()
        rows[int(pid)] = (int(ppid), state)
    seen, todo, count = {t["root"]}, [t["root"]], 0
    while todo:
        cur = todo.pop()
        for pid, (ppid, state) in rows.items():
            if ppid == cur and pid not in seen:
                seen.add(pid)
                todo.append(pid)
                count += 0 if state.startswith("Z") else 1
    return count


print(json.dumps({"leases": [leased(i) for i in v["leases"]], "tables": [descendants(t) for t in v["tables"]]}))
