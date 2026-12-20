"""🧮️ Independent model of the lease segment compaction of the content store. Reads {"marginMs","cases"} from stdin; per case a segment survives unless (a) its end marker names its exact size and the latest expiry plus the margin is not after now, (b) it was written four leases plus the margin ago or earlier, or (c) it was idle two leases and no line is in force; lines are given as offsets from now. Writes, per case, the surviving segment names and the digests in force with their latest expiry (offset from now), which must not change by the compaction.
Der unabhängige Rechner der Segmentverdichtung der Lease-Protokolle."""
import json
import sys


def model(margin, case):
    lease = case["leaseMs"]
    alive = []
    for seg in case["segments"]:
        age = seg["ageMs"]
        until = max(line["until"] for line in seg["lines"])
        if seg["marker"] == "exact":
            if until + margin <= 0:
                continue
            alive.append(seg["name"])
            continue
        if age >= lease * 4 + margin:
            continue
        if age < lease * 2:
            alive.append(seg["name"])
            continue
        if any(line["until"] > 0 for line in seg["lines"]):
            alive.append(seg["name"])
    force = {}
    for seg in case["segments"]:
        for line in seg["lines"]:
            if line["until"] > 0:
                force[str(line["digest"])] = max(force.get(str(line["digest"]), 0), line["until"])
    return {"survivors": sorted(alive), "inForce": force}


request = json.load(sys.stdin)
json.dump({"cases": [model(request["marginMs"], case) for case in request["cases"]]}, sys.stdout)
