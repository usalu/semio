"""📈 Independent oracle of the lane growth rule: from the vectors on stdin ({"margin": basis points, "inputs": [...]}) it prints the verdict, growth, drop and shortfall of each, with exact integer arithmetic.
usage: python3 -I 🐍️.py < vectors.json"""
import json, sys

v = json.load(sys.stdin)
margin = v["margin"]
out = []
for i in v["inputs"]:
    drop = i["laneIncrementalBytes"] if i["incremental"] == "off" else 0
    held = i["laneBytes"] - drop
    expected = i["peakBytes"] if i["incremental"] == "on" else i["settledBytes"]
    if expected is None:
        growth = short = 0
    else:
        growth = -(-max(0, expected - held) * (10000 + margin) // 10000)
        short = max(0, growth + i["floorBytes"] - (i["freeBytes"] + drop)) if growth > 0 else 0
    out.append({"verdict": "short" if short > 0 else "admit", "growthBytes": growth, "dropBytes": drop, "shortfallBytes": short})
print(json.dumps(out))
