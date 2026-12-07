import json
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
encoded = []
for case in cases["cases"]:
    row = {"id": case["id"], "proxyDataUrl": case["proxyDataUrl"]}
    for key in ("artifactKind", "artifactRef"):
        if case[key]:
            row[key] = case[key]
    encoded.append(json.loads(json.dumps(row)))
assert encoded == cases["expected"]
print("Four native image-link projections matched Python JSON")
