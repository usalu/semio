import json, sys
from fractions import Fraction

def place(p, row):
    if row.get("received"):
        return ["local", "received", None, None]
    idle = [w for w in row["workers"] if w["idleSlots"] >= 1 and w["concurrency"] >= w["idleSlots"]]
    if sum(w["idleSlots"] for w in idle) - max(0, row.get("inFlight") or 0) < p["minimumIdleSlots"]:
        return ["local", "no-headroom", None, None]
    trigger = None
    spare = row.get("spareMegabytes")
    if row.get("pressure") in p["pressureLevels"]:
        trigger = "pressure"
    elif spare is not None and Fraction(spare) < max(p["spareMegabytes"], -(-row["peakMegabytes"] * p["peakMarginBasisPoints"] // 10000)):
        trigger = "spare"
    elif row.get("loadPerCore") is not None and Fraction(row["loadPerCore"]).limit_denominator(1000000) >= Fraction(p["loadPerCore"]).limit_denominator(1000000):
        trigger = "load"
    elif row.get("buildUnits") is not None and row["buildUnits"] >= p["largeBuildUnits"]:
        trigger = "large"
    if trigger is None:
        return ["local", "calm", None, None]
    ship = 0 if row.get("inputBytes") is None else -(-row["inputBytes"] * 1000 // p["shipBytesPerSecond"])
    cost = row.get("costMilliseconds")
    if cost is not None and cost < (row["overheadMilliseconds"] + ship if trigger == "large" else p["contendedMinimumMilliseconds"]):
        return ["local", "cheap", None, None]
    ranked = sorted(idle, key=lambda w: (-Fraction(w["idleSlots"], w["concurrency"]), -w["idleSlots"], w["origin"]))
    return ["remote", "fleet-first", trigger, ranked[0]["origin"]]

request = json.load(sys.stdin)
print(json.dumps([place(request["policy"], row) for row in request["cases"]]))
