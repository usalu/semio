#!/usr/bin/env python3
"""Independent replay of the provenance journal: a line with an origin sets the row of its key, a line with d=1 drops it; prints ok and the case count, or the first mismatch. usage: 🐍️.py <fixture.json>"""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))
for case in data["cases"]:
    rows = {}
    for line in case["journal"]:
        name = (line["n"], line["k"], line["y"])
        rows.pop(name, None)
        if line.get("d") != 1:
            rows[name] = line["o"]
    got = sorted([{"n": n, "k": k, "y": y, "o": o} for (n, k, y), o in rows.items()], key=lambda row: (row["n"], row["k"], row["y"]))
    if got != case["live"]:
        print("mismatch:", case["name"])
        sys.exit(1)
print("ok", len(data["cases"]))
