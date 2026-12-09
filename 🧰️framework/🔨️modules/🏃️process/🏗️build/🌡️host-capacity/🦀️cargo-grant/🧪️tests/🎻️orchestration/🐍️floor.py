"""🧱️ Independent model of the cargo orchestration floor: reads {"floors": [...], "admitted": [...], "rule": {...}} on stdin and answers the floor and the check floor of every case."""
import json
import math
import sys

data = json.load(sys.stdin)
rule = data["rule"]


def floor(fixed, units):
    base = min(fixed, rule["floorMegabytes"])
    if units is None or units <= 0:
        return base
    return max(base, math.ceil((rule["baseMegabytes"] + units * rule["perUnitKilobytes"] / 1024) * (10000 + rule["marginBasisPoints"]) / 10000))


def check(row):
    carried = row["carried"]
    if row["grant"] is None or carried is None or ":" not in carried:
        return row["current"]
    grant, _, number = carried.rpartition(":")
    if grant != row["grant"] or not number.isdigit() or int(number) <= 0:
        return row["current"]
    return max(floor(row["fixed"], None), int(number))


json.dump({"floors": [floor(row["fixed"], row["units"]) for row in data["floors"]], "admitted": [check(row) for row in data["admitted"]]}, sys.stdout)
