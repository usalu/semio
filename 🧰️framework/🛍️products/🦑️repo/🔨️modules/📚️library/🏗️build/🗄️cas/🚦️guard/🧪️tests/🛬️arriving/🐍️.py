"""🛬️ Independent model of what a clean-up frees when bytes are about to arrive: the held and the arriving bytes count towards the mark together and the pass aims at the low mark. Reads the fixture on stdin and writes the amounts as JSON.
Das unabhängige Modell des Aufräumens, das zählt, was ankommt."""
import json
import math
import sys
from fractions import Fraction


def exact(value):
    return Fraction(str(value))


def collect(held, arriving, cap, high, low, running=False, floor=0):
    mark = cap * exact(low if running else high)
    if held + arriving <= mark:
        return 0
    aim = max(cap * exact(low), Fraction(floor + arriving))
    return max(0, math.ceil(held + arriving - aim))


def partition(total, used, arriving, high, low):
    if used + arriving <= total * exact(high):
        return 0
    return math.ceil(used + arriving - total * exact(low))


def whole(need, size):
    return (need + size - 1) // size


data = json.load(sys.stdin)
high, low = data["highWatermark"], data["lowWatermark"]
store, disk = data["store"], data["partition"]
json.dump({
    "cases": [collect(c["heldBytes"], c["arrivingBytes"], c["capBytes"], high, low, c.get("running", False), c.get("floorBytes", 0)) for c in data["cases"]],
    "store": [whole(collect(c["objects"] * store["objectBytes"], c["arrivingBytes"], store["capBytes"], high, low), store["objectBytes"]) for c in store["cases"]],
    "partition": [whole(partition(disk["totalBytes"], disk["usedBytes"], c["arrivingBytes"], disk["highUsedFraction"], disk["lowUsedFraction"]), disk["objectBytes"]) for c in disk["cases"]],
}, sys.stdout)
