from collections import deque
from itertools import batched
import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
for mode, expected in fixture["expected"].items():
    calls = []
    for index, points in enumerate(fixture["gestures"]):
        if index:
            calls.append(["task"])
        calls.append(["begin", 0])
        capacity = fixture["capacity"]
        batches = [deque(points, maxlen=capacity)] if mode == "newest" else batched(points, capacity)
        calls.extend(["live", list(batch)] for batch in batches)
        calls.append(["end", points[-1]])
    assert calls == expected, mode
    print(mode, json.dumps(calls, separators=(",", ":")))
