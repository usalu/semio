import json, sys
d = json.load(open(sys.argv[1], encoding="utf8"))
def verdict(wanted, kept, reclaimable, capacity, free, reserve=0):
    if wanted == 0: return "place"
    if wanted > capacity or (free is not None and wanted + reserve > free + kept + reclaimable): return "refuse"
    if kept + wanted > capacity or (free is not None and wanted + reserve > free + reclaimable): return "wait"
    return "place"
bad = 0
for row in d["verdict"]:
    got = verdict(row["wantedBytes"], row["keptBytes"], row["reclaimableBytes"], row["capacityBytes"], row["freeBytes"])
    if got != row["expect"]: bad += 1; print("MISMATCH", row["name"], got)
for row in d["room"]:
    need, lanes = row["need"], row["lanes"]
    held = lambda lane: lane["claimed"] or lane["id"] in need["requested"]
    size = lambda lane: lane.get("bytes") or 0
    kept = sum(size(lane) for lane in lanes if held(lane))
    reclaimable = sum(size(lane) for lane in lanes) - kept
    growth = sum(max(0, need["wantedBytes"] - size(lane)) for lane in lanes if held(lane) and lane.get("flavour") == need.get("flavour"))
    free = need["volume"][1] if need.get("volume") else None
    got = verdict(need["wantedBytes"], kept, reclaimable, need["capacityBytes"], free, growth + need.get("floorBytes", 0))
    expect = row["expect"]
    want = "refuse" if expect["shortage"] else "wait" if expect["waiting"] else "place"
    if got != want: bad += 1; print("MISMATCH room", row["name"], got, want)
print("verdict rows", len(d["verdict"]), "room rows", len(d["room"]), "mismatches", bad)
sys.exit(1 if bad else 0)
