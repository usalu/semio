#!/usr/bin/env python3
"""🛤️ Independent oracle of the light lane. It shares no code with the TypeScript or Rust evaluators: from the fixture alone it recomputes which requests the lane admits and the free memory the heavy requests see, with the standard library only.

usage: python3 -I 🐍️.py   prints a JSON list of {"laneAdmits": [...], "heavyView": n} per case
Python 3.9 compatible."""
import json, os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def solve(case):
    if not case["lane"]:
        return {"laneAdmits": [], "heavyView": case["availableMegabytes"]}
    size, limit = FIXTURE["lane"]["megabytes"], FIXTURE["lane"]["maximumRequestMegabytes"]
    held = sum(g["reservedMegabytes"] for g in case["grants"] if not g.get("nested") and g["reservedMegabytes"] <= limit)
    small = [w for w in case["waiters"] if w["megabytes"] <= limit and not w.get("elastic")]
    small.sort(key=lambda w: (-w["waitedSeconds"], w["id"]))
    used, admitted = held, []
    for w in small:
        if case["pressure"] != "critical" and used + w["megabytes"] <= size:
            used += w["megabytes"]
            admitted.append(w["id"])
    return {"laneAdmits": admitted, "heavyView": max(0, case["availableMegabytes"] - max(0, size - held))}


if __name__ == "__main__":
    print(json.dumps([solve(case) for case in FIXTURE["cases"]]))
