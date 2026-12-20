"""Independent oracle of the unit cache bound: the start and target free bytes of a volume, the bytes the bound frees and the collection pressure; reads the schema policy and the vector file."""
import json, sys

g = json.load(open(sys.argv[1]))["definitions"]["Policy"]["const"]["gc"]
v = json.load(open(sys.argv[2]))


def bound(volume):
    if volume < g["boundMinimumVolumeBytes"]:
        return None
    cap = int(volume * g["boundMaximumShare"])
    start = min(g["laneMinimumFreeBytes"] + g["boundHeadroomBytes"], cap)
    return [start, max(start, min(g["boundTargetFreeBytes"], cap))]


def need(volume, free):
    b = bound(volume)
    return b[1] - free if b and free < b[0] else 0


def below(volume):
    share = volume - int(volume * g["highWaterShare"])
    room = volume - int(volume * g["lowWaterShare"])
    return max(share, min(g["collectAboveFreeBytes"], room - g["watchMinimumGapBytes"]))


def decide(i):
    age = float("inf") if i["lastLaunchMs"] is None else i["nowMs"] - i["lastLaunchMs"]
    b = bound(i["volume"])
    if b and i["free"] < b[0] and i["free"] >= i["emergency"]:
        return "throttled" if age < g["collectorIntervalMilliseconds"] else "launch"
    used = i["volume"] - i["free"]
    if used <= int(i["volume"] * g["lowWaterShare"]):
        return "maintain" if age >= g["maintenanceIntervalMilliseconds"] else "enough"
    if i["free"] >= below(i["volume"]):
        return "throttled" if age < g["collectorIntervalMilliseconds"] else "watch"
    if i["free"] < i["emergency"]:
        return "collect-now"
    return "throttled" if age < g["collectorIntervalMilliseconds"] else "launch"


print(json.dumps({"bounds": [bound(r["volume"]) for r in v["volumes"]], "needs": [need(r["volume"], r["free"]) for r in v["volumes"]], "pressure": [decide(i) for i in v["pressure"]]}))
