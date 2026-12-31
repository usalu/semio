"""🏠️ Independent model of the light lane beside resident services: which of the waiting small requests start, oldest first, and what the lane withholds from the heavy ones. Reads {policy,cases} on stdin."""
import json, sys

data = json.load(sys.stdin)
policy = data["policy"]
memory, lane, aging = policy["memory"], policy["lightLane"], policy["wait"]["agingMilliseconds"] / 1000


def share(total, points, low, high):
    return min(total, max(low, min(high, total * points // 10000)))


def answer(case):
    total = case["totalMegabytes"]
    floor = share(total, memory["floorBasisPoints"], memory["floorMinimumMegabytes"], memory["floorMaximumMegabytes"])
    reserve = share(total, memory["interactiveReserveBasisPoints"], memory["interactiveReserveMinimumMegabytes"], memory["interactiveReserveMaximumMegabytes"])
    ceiling = max(0, total - floor - reserve) * memory["budgetBasisPoints"] // 10000
    limit = lane["maximumRequestMegabytes"]
    inside, outside = 0, 0
    for grant in case["grants"]:
        if grant["priority"] == "lent":
            outside += grant["reservedMegabytes"]
            continue
        resident = grant["ageSeconds"] >= aging
        if grant["reservedMegabytes"] <= limit and not resident:
            inside += grant["reservedMegabytes"]
        else:
            outside += grant["reservedMegabytes"]
    room = min(lane["megabytes"], total * lane["scaleBasisPoints"] // 10000, max(0, ceiling - outside))
    started, taken = [], 0
    for at, row in sorted(enumerate(case["waiting"]), key=lambda pair: -pair[1]["waitingSeconds"]):
        need = min(row["leastMegabytes"], row["wantedMegabytes"])
        if need <= limit and case["pressure"] != "critical" and inside + taken + need <= room:
            started.append(at)
            taken += need
    return {"name": case["name"], "started": sorted(started), "withheld": min(case["availableMegabytes"], max(0, room - inside))}


print(json.dumps([answer(case) for case in data["cases"]], ensure_ascii=False))
