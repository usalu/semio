#!/usr/bin/env python3
"""🧊️ Independent oracle of the cold forecast of a metadata unit (standard library only): the source size model, held to headroom over the largest measured metadata peak once enough exist. usage: python3 -I 🐍️.py   prints the bytes of the fixture cases."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
read = lambda *parts: json.load(open(os.path.join(HERE, *parts), encoding="utf8"))
POLICY = {**read("..", "..", "🧬️schema", "🔣️.json")["definitions"]["Policy"]["const"], **read("..", "..", "📒️learned-peaks", "🧬️schema", "🔣️.json")["definitions"]["LearnedPeaksPolicyV1"]["const"]}


def forecast(case):
    cold = max(math.ceil(POLICY["coldBaseBytes"] + POLICY["coldBytesPerKloc"] * case["kloc"]), POLICY["floorBytes"])
    peaks = [row["peakMegabytes"] * 1048576 for row in case["rows"] if row["key"].endswith("|metadata")]
    if not case["key"].endswith("|metadata") or len(peaks) < POLICY["componentColdMinimumRows"]:
        return cold
    return min(cold, max(math.ceil(POLICY["headroom"] * max(peaks)), POLICY["floorBytes"]))


print(json.dumps([forecast(case) for case in read("🔣️.json")["cases"]]))
