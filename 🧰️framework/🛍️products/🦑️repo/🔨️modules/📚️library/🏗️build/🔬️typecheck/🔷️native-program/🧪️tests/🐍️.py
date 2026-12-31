#!/usr/bin/env python3
"""🐍️ The booking rule computed apart from the module: the megabytes of each asked loaded count from the module's policy. Usage: 🐍️.py <policy> <json of {loaded:[...],capacity:{overrides}}>."""
import json, math, sys

capacity = json.load(open(sys.argv[1], encoding="utf8"))["capacity"]
asked = json.loads(sys.argv[2])
capacity.update(asked.get("capacity", {}))
points = sorted(capacity["size"]["sets"][asked.get("set", 0)]["points"])


def need(loaded):
    if loaded is None or loaded > points[-1][0]:
        return capacity["firstRunMegabytes"]
    reached = next(index for index, point in enumerate(points) if point[0] >= loaded)
    peak = max(point[1] for point in points[: reached + 1])
    margin = math.ceil(peak * (10000 + capacity["size"]["marginBasisPoints"]) / 10000)
    return max(capacity["minimumMegabytes"], min(capacity["firstRunMegabytes"], margin + capacity["parentMegabytes"]))


def learns(loaded):
    chosen = capacity["size"]["sets"][asked.get("set", 0)]
    if loaded is None or loaded > points[-1][0]:
        return capacity["classes"]["beyond"]
    step = next(point[0] for point in points if point[0] >= loaded)
    return f'{capacity["classes"]["ranged"]}:{chosen["id"]}:{step}'


print(json.dumps([(learns if asked.get("classes") else need)(loaded) for loaded in asked["loaded"]]))
