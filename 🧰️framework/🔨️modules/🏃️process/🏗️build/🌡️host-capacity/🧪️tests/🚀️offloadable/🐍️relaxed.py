"""🚀️ Independent model: reads {"minimumMegabytes","floorMegabytes","headOfLineMilliseconds","cases":[...]} on stdin and answers per case whether the reduced start applies (`floor < minimum` and offloadable or waited past the head of the line) and fits the memory the host has."""
import json
import sys

data = json.load(sys.stdin)
out = []
for row in data["cases"]:
    relaxed = data["floorMegabytes"] < data["minimumMegabytes"] and (row["offloadable"] or row["waited"] >= data["headOfLineMilliseconds"])
    out.append(relaxed and row["available"] >= data["floorMegabytes"] + 2048)
json.dump(out, sys.stdout)
