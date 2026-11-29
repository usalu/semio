#!/usr/bin/env python3
"""🐍️ Independent model of the memory decision for a running whole-graph read (standard library only): a machine that is not short never touches a read, a read that published lately is working, children are shed before anything is stopped (largest first until the rest fits what the gate funded for them), and only a read without children whose own memory is at the factor times its grant is stopped. Prints one object per row."""
import json, sys

doc = json.load(open(sys.argv[1], encoding="utf-8"))
p = doc["policy"]
out = []
for r in doc["rows"]:
    grant = r["parentGrantMegabytes"] or 0
    funded = max(0, r["grantedMegabytes"] - grant, grant - r["parentMegabytes"])
    sizes = sorted(r["children"], key=lambda c: (-c["megabytes"], c["pid"]))
    live = sum(c["megabytes"] for c in sizes)
    short = r["pressure"] == "critical" or (r["pressure"] != "normal" and r["availableMegabytes"] < p["memoryShortMegabytes"])
    age = r["shedAgeMilliseconds"]
    if not short:
        res = ("none", "calm", [])
    elif r["silentMilliseconds"] < p["memoryOverrunMilliseconds"]:
        res = ("none", "working", [])
    elif sizes:
        if age is not None and age < p["memoryShedSettleMilliseconds"]:
            res = ("none", "settling", [])
        elif live < p["memoryOverrunFactor"] * funded:
            res = ("shed", "largest", [sizes[0]["pid"]])
        else:
            gone, rest = [], live
            for c in sizes:
                if rest <= funded:
                    break
                gone.append(c["pid"])
                rest -= c["megabytes"]
            res = ("shed", "over-budget", gone) if gone else ("shed", "largest", [sizes[0]["pid"]])
    elif not grant:
        res = ("none", "unfunded", [])
    elif r["parentMegabytes"] >= p["memoryOverrunFactor"] * grant:
        res = ("stop", "parent-over-grant", [])
    else:
        res = ("none", "within-grant", [])
    old = (r["parentMegabytes"] + live >= 2 * grant and grant > 0 and r["pressure"] != "normal" and r["silentMilliseconds"] >= p["memoryOverrunMilliseconds"])
    out.append({"action": res[0], "why": res[1], "pids": res[2], "oldRuleStops": old})
print(json.dumps(out))
