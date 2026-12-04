#!/usr/bin/env python3
"""Independent oracle of the run-alone queue: computes the start time of every pass of the fixture from its own law, with no code of the implementation.

Law: a pass whose need fits the free part of the grant starts at once, in order, unless an earlier pass has not started yet. A pass whose need exceeds the whole grant beside the controller waits only for the passes of its own build: it starts when all of them have ended, or at the bound when they have not, whatever else the machine runs. It then holds the whole rest of the grant, so a later pass starts only when memory is free again. Times round up to the step of the fake clock."""
import json, math, os, sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fixture = json.load(open(os.path.join(root, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
step = fixture["stepMilliseconds"]
bound = fixture["boundMilliseconds"]
usable = fixture["grantMegabytes"] - fixture["baselineMegabytes"]


def ceil_step(value):
    return int(math.ceil(value / step) * step)


def solve(passes):
    started = {}
    held = {}
    previous_start = 0
    for row in passes:
        need = row["peakMegabytes"]
        ends = [(p["endsAtMilliseconds"], p["name"]) for p in passes if p["name"] in started]
        if need > usable:
            if any(end is None for end, _ in ends):
                start = bound
            else:
                start = min(max([end for end, _ in ends], default=0), bound)
            amount = usable
        else:
            start = 0
            amount = need
            free = usable
            for name, (reserved, end) in held.items():
                if end is None or end > start:
                    free -= reserved
            if amount > free:
                releasing = sorted(end for reserved, end in held.values() if end is not None)
                for end in releasing:
                    start = max(start, end)
                    free = usable - sum(r for r, e in held.values() if e is None or e > start)
                    if amount <= free:
                        break
        start = ceil_step(max(start, previous_start))
        started[row["name"]] = start
        held[row["name"]] = (amount, row["endsAtMilliseconds"])
        previous_start = start
    return started


print(json.dumps({case["name"]: solve(case["passes"]) for case in fixture["cases"]}, ensure_ascii=False))
