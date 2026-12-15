import json, sys
d = json.load(open(sys.argv[1]))
def verdict(w, kept, rec, cap, free):
    if w == 0: return "place"
    if w > cap or (free is not None and w > free + kept + rec): return "refuse"
    if kept + w > cap or (free is not None and w > free + rec): return "wait"
    return "place"
bad = 0
for r in d["verdict"]:
    got = verdict(r["wantedBytes"], r["keptBytes"], r["reclaimableBytes"], r["capacityBytes"], r["freeBytes"])
    if got != r["expect"]: bad += 1; print("MISMATCH", r["name"], got)
for r in d["room"]:
    need = r["need"]; lanes = r["lanes"]
    kept = sum(l["bytes"] for l in lanes if l["claimed"] or l["id"] in need["requested"])
    rec = sum(l["bytes"] for l in lanes) - kept
    if need["wantedBytes"] == 0 or not need.get("placing", True) and False: continue
    free = need["volume"][1] if "volume" in need else None
    v = verdict(need["wantedBytes"], kept, rec, need["capacityBytes"], free)
    e = r["expect"]
    want = "refuse" if e["shortage"] else "wait" if e["waiting"] else "place"
    if v != want: bad += 1; print("MISMATCH room", r["name"], v, want)
print("verdict rows", len(d["verdict"]), "room rows", len(d["room"]), "mismatches", bad)
sys.exit(1 if bad else 0)
