"""🐍️ Independent reading of the rule that decides whether a worker starts a cache collection of its own."""
import json
import sys

data = json.load(sys.stdin)
cooldown, aged = data["rules"]["cooldownMilliseconds"], data["rules"]["agedMilliseconds"]


def verdict(volume, last):
    free, floor, step = volume["freeBytes"], volume["floorBytes"], volume["stepBytes"]
    if free >= floor:
        return "above-floor"
    if last is None:
        return "first"
    age, left = last["ageMilliseconds"], last.get("freeBytesAfter")
    checks = [
        (age < cooldown, "cooldown"),
        (free < step, "critical"),
        (floor != last["floorBytes"], "floor-changed"),
        (left is None, "unfinished"),
        (left is not None and left - last["freeBytes"] >= step, "productive"),
        (left is not None and left - free >= step, "disk-fell"),
        (age >= aged, "aged"),
    ]
    return next((name for holds, name in checks if holds), "unchanged")


print(json.dumps([verdict(c["volume"], c["last"]) for c in data["verdicts"]]))
