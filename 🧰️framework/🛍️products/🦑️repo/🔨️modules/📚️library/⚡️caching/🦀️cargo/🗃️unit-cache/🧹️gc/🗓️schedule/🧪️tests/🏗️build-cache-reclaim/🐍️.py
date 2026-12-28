"""🐍️ Independent model of the build cache reclaim size: due when the free bytes are below the reserve; then the gap to the reserve plus the target, at least the minimum and at most the maximum. Reads {"cases": [{freeGib, reserveGib}]} from stdin, writes {"results": [GiB], "rested": [bool]}; `rests` ([{nowMs, lastMs or null}], optional) asks whether the cooldown since the last start is over, a start in the future holding nothing."""
import json
import sys

GIB = 1073741824
schema = json.load(open(sys.argv[1], encoding="utf8"))
payload = json.load(sys.stdin)
out = []
for case in payload["cases"]:
    goal = case["reserveGib"] * GIB + schema["targetAboveReserveBytes"]
    free = case["freeGib"] * GIB
    if free >= case["reserveGib"] * GIB:
        out.append(0)
        continue
    out.append(round(min(schema["maximumBytes"], max(schema["minimumBytes"], goal - free)) / GIB, 2))
rested = []
for rest in payload.get("rests", []):
    elapsed = None if rest["lastMs"] is None else rest["nowMs"] - rest["lastMs"]
    rested.append(not (elapsed is not None and 0 <= elapsed < schema["cooldownMilliseconds"]))
json.dump({"results": out, "rested": rested}, sys.stdout)
