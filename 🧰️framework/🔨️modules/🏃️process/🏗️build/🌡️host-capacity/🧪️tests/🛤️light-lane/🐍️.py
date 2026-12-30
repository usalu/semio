#!/usr/bin/env python3
"""🛤️ Independent oracle of the light lane. It shares no code with the TypeScript or Rust evaluators: from the fixture alone it recomputes which requests the lane admits, the free memory the heavy requests see and which requests bypass a far head of the heavy queue (the room now below 75 % of its need, waited the batch deadline: at most six requests that fit the room now run ahead of it), with the standard library only.

usage: python3 -I 🐍️.py [fixture name]   prints a JSON list of {"laneAdmits": [...], "heavyView": n, "farAdmits": [...]} per case
Python 3.9 compatible."""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", sys.argv[1] if len(sys.argv) > 1 else "🔣️.json"), encoding="utf8"))


def bypass(case, lane, view):
    room = view - FIXTURE["totalMegabytes"] * 1250 // 10000
    queue = sorted((w for w in case["waiters"] if w["id"] not in lane), key=lambda w: (-w["waitedSeconds"], w["id"]))
    if not queue or case["pressure"] == "critical":
        return []
    head, admitted = queue[0], []
    if head["megabytes"] <= room or room * 10000 >= head["megabytes"] * 7500 or head["waitedSeconds"] < 300:
        return []
    for w in queue[1:]:
        if len(admitted) < 6 and w["megabytes"] <= room:
            room -= w["megabytes"]
            admitted.append(w["id"])
    return admitted


def solve(case):
    if not case["lane"]:
        return {"laneAdmits": [], "heavyView": case["availableMegabytes"], "farAdmits": bypass(case, [], case["availableMegabytes"])}
    size, limit = FIXTURE["lane"]["megabytes"], FIXTURE["lane"]["maximumRequestMegabytes"]
    held = sum(g["reservedMegabytes"] for g in case["grants"] if not g.get("nested") and g["reservedMegabytes"] <= limit)
    small = [w for w in case["waiters"] if w["megabytes"] <= limit and not w.get("elastic")]
    small.sort(key=lambda w: (-w["waitedSeconds"], w["id"]))
    used, admitted = held, []
    for w in small:
        if case["pressure"] != "critical" and used + w["megabytes"] <= size:
            used += w["megabytes"]
            admitted.append(w["id"])
    view = max(0, case["availableMegabytes"] - max(0, size - held))
    return {"laneAdmits": admitted, "heavyView": view, "farAdmits": bypass(case, admitted, view)}


if __name__ == "__main__":
    print(json.dumps([solve(case) for case in FIXTURE["cases"]]))
