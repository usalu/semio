"""🚛️ Independent Python oracle of the beyond-host rule (standard library only): a unit is beyond a machine when max(carving entry measuredMegabytes for its (crate, target) else 0, learned peak else 0) is greater than the final budget of the active worker class and the machine's megabytes are at most the class host megabytes. a unit whose peak is above the `holdable` megabytes the machine can ever hold is `larger` than the machine, whatever the class. usage: 🐍️.py <schema.json> <vectors.json> prints a JSON list, one per case: `budget`, `larger` or null."""
import json, sys

schema = json.load(open(sys.argv[1]))
policy = schema["definitions"]["Policy"]["const"]["unitCeiling"]
cls = policy["classes"][policy["workerClass"]]
vectors = json.load(open(sys.argv[2]))
carving = {(e["crate"], e["target"]): e["measuredMegabytes"] for e in policy["carving"]}


def kind(c):
    peak = max(carving.get((c["crate"], c["target"]), 0), c["learned"] or 0)
    if c.get("holdable") is not None and peak > c["holdable"]:
        return "larger"
    return "budget" if peak > cls["finalMegabytes"] and c["host"] <= cls["hostMegabytes"] else None


print(json.dumps([kind(c) for c in vectors["cases"]]))
