import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {"inside": {}, "outside": {}}
for namespace in fixture["namespaces"]:
    out["inside"][namespace] = fixture["workspace"]
    out["outside"][namespace] = fixture["source"]
print(json.dumps(out))
