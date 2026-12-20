import json, math, sys

document = json.load(open(sys.argv[1], encoding="utf-8"))
margin, minimum, maximum = int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
out = []
for case in document["cases"]:
    needs = []
    for path in case["paths"]:
        peak = case["peaks"].get(path)
        needs.append(document["default"] if peak is None else min(maximum, max(minimum, math.ceil(peak * margin / 10000))))
    out.append(max(needs) if needs else document["default"])
print(json.dumps(out))
