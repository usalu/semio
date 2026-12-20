"""Independent oracle of the watch rules: pressure decision and need of an image, host need, relief order and the idle-lane plan. Reads the schema policy and a JSON document of inputs on stdin: {"inputs":[...pressure inputs], "hosts":[...free bytes], "relief":[...], "plans":[...]}."""
import json, sys

policy = json.load(open(sys.argv[1]))["definitions"]["Policy"]["const"]
r, e = policy["watch"], policy["relief"]
v = json.load(sys.stdin)


def below(volume):
    share = volume - int(volume * r["highWaterShare"])
    room = volume - int(volume * r["lowWaterShare"])
    return max(share, min(r["collectAboveFreeBytes"], room - r["watchMinimumGapBytes"]))


def bound(volume):
    if volume < r["boundMinimumVolumeBytes"]:
        return None
    cap = int(volume * r["boundMaximumShare"])
    start = min(r["laneMinimumFreeBytes"] + r["boundHeadroomBytes"], cap)
    return start, max(start, min(r["boundTargetFreeBytes"], cap))


def need(volume, free):
    used = max(0, volume - free)
    water = used - int(volume * r["lowWaterShare"]) if free < below(volume) else 0
    b = bound(volume)
    return max(water, b[1] - free if b and free < b[0] else 0)


def decide(i):
    age = float("inf") if i["lastLaunchMs"] is None else i["nowMs"] - i["lastLaunchMs"]
    used = i["volumeBytes"] - i["freeBytes"]
    b = bound(i["volumeBytes"])
    if b and i["freeBytes"] < b[0] and i["freeBytes"] >= i["emergencyBytes"]:
        return "throttled" if age < r["collectorIntervalMilliseconds"] else "launch"
    if used <= int(i["volumeBytes"] * r["lowWaterShare"]):
        return "maintain" if age >= r["maintenanceIntervalMilliseconds"] else "enough"
    if i["freeBytes"] >= below(i["volumeBytes"]):
        return "throttled" if age < r["collectorIntervalMilliseconds"] else "watch"
    if i["freeBytes"] < i["emergencyBytes"]:
        return "collect-now"
    return "throttled" if age < r["collectorIntervalMilliseconds"] else "launch"


def host_need(free):
    return e["hardHostFreeBytes"] - free + e["floorFreeBytes"] if free < e["hardHostFreeBytes"] else 0


def order(lanes, allow_own):
    idle = sorted([l for l in lanes if not l["live"] and not l.get("held")], key=lambda l: (l["lastUsedMs"], l["id"]))
    return [l for l in idle if not l.get("retained")] + [l for l in idle if l.get("retained") and (allow_own or not l.get("own"))]


def plan(case):
    host = case.get("hostNeedBytes", 0)
    wanted = max(case.get("demandBytes", 0), host)
    removed, freed = [], 0
    for lane in order(case["lanes"], host > 0):
        if freed >= wanted:
            break
        removed.append(lane["id"])
        freed += lane["bytes"]
    return sorted(removed)


def relief(case):
    removed, freed = [], 0
    for lane in order(case["lanes"], case["allowOwn"]):
        if freed >= case["needBytes"]:
            break
        removed.append(lane["id"])
        freed += lane["bytes"]
    return removed


print(json.dumps({
    "pressure": [{"need": need(i["volumeBytes"], i["freeBytes"]), "decision": decide(i)} for i in v["inputs"]],
    "hosts": [host_need(h) for h in v["hosts"]],
    "relief": [relief(c) for c in v["relief"]],
    "plans": [plan(c["input"]) for c in v["plans"]],
}))
