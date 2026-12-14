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
        short = max(0, growth + i["floorBytes"] + i["reservedBytes"] - (i["freeBytes"] + drop)) if growth > 0 else 0
    out.append({"verdict": "short" if short > 0 else "admit", "growthBytes": growth, "dropBytes": drop, "shortfallBytes": short})
reservations = []
for r in v.get("reservations", []):
    total = peers = 0
    for row in r["rows"]:
        if row["image"] == r["image"] and row["lane"] == r["lane"]:
            continue
        if row["image"] != r["image"] and not (row["hostBound"] and r["hostBound"]):
            continue
        left = max(0, min(r["rampMilliseconds"], r["rampMilliseconds"] - (r["nowMs"] - row["atMs"])))
        held = row["bytes"] * left // r["rampMilliseconds"]
        if held > 0:
            total += held
            peers += 1
    reservations.append({"reservedBytes": total, "peers": peers})
print(json.dumps({"growth": out, "reservations": reservations}))
