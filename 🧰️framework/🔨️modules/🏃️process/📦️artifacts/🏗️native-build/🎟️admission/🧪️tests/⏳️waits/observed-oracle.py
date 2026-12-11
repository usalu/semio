"""Independent oracle of `observedGrantMegabytesV1`: counts instead of indexing, so it shares no code path with the rank arithmetic of the implementation."""
import json, math, sys
out = []
for case in json.load(open(sys.argv[1]))["cases"]:
    values = case["estimatesBytes"]
    if not values:
        out.append(0)
        continue
    best = min(v for v in values if sum(1 for x in values if x <= v) * 10000 >= case["quantileBasisPoints"] * len(values))
    out.append(math.ceil((case["overheadBytes"] + best) / (1 << 20)))
print(json.dumps(out))
