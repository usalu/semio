"""🐍️ Independent Python reading of when a waiting call is told that it cannot be served: once every reading of the last `windowSeconds`, none further than `gapSeconds` from the one before, showed less that can come free than it needs. Prints per world the second of the refusal (null: never) and the most seen in that time."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))


def readings(world):
    blips = dict(world["blips"])
    for second in range(0, world["untilSeconds"] + 1, FIX["everySeconds"]):
        if not any(low < second < high for low, high in world["silences"]):
            yield second, blips.get(second, world["reachable"])


def refused(world):
    seen = []
    for second, reachable in readings(world):
        if seen and second - seen[-1][0] > FIX["gapSeconds"]:
            seen = []
        if reachable >= FIX["leastMegabytes"]:
            seen = []
            continue
        seen.append((second, reachable))
        if second - seen[0][0] >= FIX["windowSeconds"]:
            return {"second": second, "most": max(row[1] for row in seen)}
    return None


def m18():
    """Which of the published waiters no release could serve: what can come free is the available memory and everything the listed grants hold, less the floor and what services never give back, and never more than the machine less floor, interactive reserve and services."""
    records = json.load(open(os.path.join(HERE, "🧫️fixtures", "📇️m18.json"), encoding="utf-8"))
    assumed, grants = records["assumed"], records["grants"]
    total, floor = assumed["totalMegabytes"], assumed["floorMegabytes"]
    services = sum(row["observedMegabytes"] for row in grants if row["operation"] in records["persistentOperations"])
    freed = min(records["grantableMegabytes"] + floor + sum(row["observedMegabytes"] for row in grants), total) - floor - services
    most = min(freed, total - floor - assumed["interactiveReserveMegabytes"] - services)
    return {"reachable": most, "outOfReach": [row["leastMegabytes"] > most for row in records["waiters"]]}


if __name__ == "__main__":
    print(json.dumps({"worlds": [refused(world) for world in FIX["worlds"]], "m18": m18()}))
