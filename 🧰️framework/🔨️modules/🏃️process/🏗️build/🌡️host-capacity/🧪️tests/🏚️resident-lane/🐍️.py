"""🏚️ Independent reading of the lane lent past a resident small grant: stdin is {"policy", "totalMegabytes", "cases"}, stdout one row per case with the megabytes the lent class is given (`room`) and whether the ask fits."""
import json
import sys


def clamp(value, low, high):
    return max(low, min(high, value))


def room(policy, total, case):
    memory, lane = policy["memory"], policy["lightLane"]
    charge_rules = memory["pressureCharge"]
    floor = clamp(total * memory["floorBasisPoints"] // 10000, memory["floorMinimumMegabytes"], memory["floorMaximumMegabytes"])
    reserve = clamp(total * memory["interactiveReserveBasisPoints"] // 10000, memory["interactiveReserveMinimumMegabytes"], memory["interactiveReserveMaximumMegabytes"])
    available = case["availableMegabytes"]
    swapped = max(0, case["swapUsedMegabytes"] - total * charge_rules["swapToleratedBasisPoints"] // 10000) * charge_rules["swapBasisPoints"] // 10000
    taken = min(available, swapped, total * charge_rules["maximumBasisPoints"] // 10000)
    grants = case["grants"]
    managed = sum(row["observedMegabytes"] for row in grants)
    unmanaged = max(total - available - managed, 0) + taken
    ramp, look = memory["rampMilliseconds"], memory["rampLookaheadMilliseconds"]
    committed = unrealized = 0
    for row in grants:
        age, held, charged = row["ageSeconds"] * 1000, row["observedMegabytes"], row["charged"]
        ramping = age < ramp
        committed += max(charged, held) if ramping or row.get("retainReservation") else held
        missing = max(0, charged - held)
        if ramping:
            missing = min(missing, max(0, (charged * min(age + look, ramp) + ramp - 1) // ramp - held))
        unrealized += missing
    observed = available - taken - floor - unrealized
    budget = max(0, total - floor - max(unmanaged, reserve)) - committed
    full = min(observed, budget)
    small = [row for row in grants if row["priority"] != "lent" and row["reservedMegabytes"] <= lane["maximumRequestMegabytes"]]
    if not any(row["ageSeconds"] * 1000 < policy["wait"]["agingMilliseconds"] for row in small):
        return max(0, full)
    size = min(lane["megabytes"], total * lane["scaleBasisPoints"] // 10000)
    ceiling = total - floor - reserve
    others = sum(row["reservedMegabytes"] for row in grants if row not in small)
    used = sum(row["reservedMegabytes"] for row in small)
    withheld = max(0, min(size, max(0, ceiling - others)) - used)
    return max(0, min(observed - withheld, budget))


given = json.load(sys.stdin)
rows = []
for each in given["cases"]:
    free = room(given["policy"], given["totalMegabytes"], each)
    rows.append({"name": each["name"], "admits": each["askMegabytes"] <= free, "room": free})
json.dump(rows, sys.stdout)
