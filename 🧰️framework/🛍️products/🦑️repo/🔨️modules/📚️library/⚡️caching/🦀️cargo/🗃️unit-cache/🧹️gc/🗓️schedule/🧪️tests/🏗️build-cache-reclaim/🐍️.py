"""🐍️ Independent model of the build cache reclaim size: due when the free bytes are below reserve plus the target; then the gap to it, at least the minimum and at most the maximum. Reads {"cases": [{freeGib, reserveGib}]} from stdin, writes {"results": [GiB]}."""
import json
import sys

GIB = 1073741824
schema = json.load(open(sys.argv[1], encoding="utf8"))
payload = json.load(sys.stdin)
out = []
for case in payload["cases"]:
    goal = case["reserveGib"] * GIB + schema["targetAboveReserveBytes"]
    free = case["freeGib"] * GIB
    if free >= goal:
        out.append(0)
        continue
    out.append(round(min(schema["maximumBytes"], max(schema["minimumBytes"], goal - free)) / GIB, 2))
json.dump({"results": out}, sys.stdout)
