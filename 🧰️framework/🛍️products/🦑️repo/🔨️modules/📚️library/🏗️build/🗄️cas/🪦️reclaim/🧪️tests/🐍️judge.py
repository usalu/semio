"""Independent oracle of the reclaim verdict of one object: reads {"minimumAgeMs", "cases":[{"facts"}]} on stdin and prints the verdict of each."""
import json, sys

v = json.load(sys.stdin)


def verdict(f):
    if not f["exists"] or not f["isFile"]:
        return "missing"
    foreign = f["links"] - f["keepers"] if f["links"] > 1 else f["links"]
    if not f["held"] and foreign > 1:
        return "shared"
    for flag, name in (("pinned", "pinned"), ("held", "held"), ("leased", "leased")):
        if f[flag]:
            return name
    return "recent" if f["ageMs"] < v["minimumAgeMs"] else "reclaim"


print(json.dumps([verdict(c["facts"]) for c in v["cases"]]))
