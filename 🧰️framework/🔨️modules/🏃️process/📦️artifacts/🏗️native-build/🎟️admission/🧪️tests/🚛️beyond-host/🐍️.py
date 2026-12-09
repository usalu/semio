"""🚛️ Independent Python oracle of the beyond-host rule (standard library only): a unit is beyond a machine when max(carving entry measuredMegabytes for its (crate, target) else 0, learned peak else 0) is greater than the final budget of the active worker class and the machine's megabytes are at most the class host megabytes. a unit whose peak is above the `holdable` megabytes the machine can ever hold is `larger` than the machine, whatever the class, where the peak is the forecast the broker reserves: ceil(peak * headroom). usage: 🐍️.py <schema.json> <vectors.json> prints a JSON list, one per case: `budget`, `larger` or null."""
import json, math, sys

schema = json.load(open(sys.argv[1]))
policy = schema["definitions"]["UnitCeilingPolicyV1"]["const"]
cls = policy["classes"][policy["workerClass"]]
headroom = json.load(open(sys.argv[2]))["definitions"]["LearnedPeaksPolicyV1"]["const"]["headroom"]
vectors = json.load(open(sys.argv[3]))
carving = {(e["crate"], e["target"]): e for e in policy["carving"]}


def kind(c):
    entry = carving.get((c["crate"], c["target"]), {})
    peak = max(0 if c.get("lto") in entry.get("excludeLto", []) else entry.get("measuredMegabytes", 0), c["learned"] or 0)
    if c.get("holdable") is not None and math.ceil(peak * headroom) > c["holdable"]:
        return "larger"
    return "budget" if peak > cls["finalMegabytes"] and c["host"] <= cls["hostMegabytes"] else None


print(json.dumps([kind(c) for c in vectors["cases"]]))
