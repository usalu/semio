import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {}
for case in fixture["cases"]:
    held = case["needs"] in case["snapshot"]
    out[case["id"]] = {"outcome": "settled" if held else "refused", "attempts": 1, "live": case["live"], "snapshot": case["snapshot"], "moved": False}
print(json.dumps(out))
