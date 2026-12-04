import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {}
for scenario in fixture["scenarios"]:
    held = set(scenario["snapshot"])
    dropped = sorted(path for path in scenario["remembered"] if path not in held)
    forgotten = sorted({owner for path in dropped for owner in scenario["readers"].get(path, [])})
    out[scenario["id"]] = {
        "attempts": 1 if not dropped else 2,
        "reconciledAttempts": 1,
        "absent": dropped,
        "dropped": dropped,
        "forgotten": forgotten,
        "members": sorted(held),
        "volatile": [],
    }
print(json.dumps(out))
