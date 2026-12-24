"""🧾️ Reads crossings.json: per action the time until the result shows, split into guest, waiting on the way in and out, and shell time between crossings. usage: python3 -I crossings.py <crossings.json>"""
import json, sys
from collections import defaultdict
from statistics import median
data = json.load(open(sys.argv[1]))
def split(run):
    rows = [r for r in run["x"] if r.get("t") and r["at"] - run["t0"] < run["seen"]]
    t = lambda r, k: r["t"].get(k)
    out = defaultdict(float); kinds = defaultdict(lambda: [0, 0.0, 0.0, 0, 0, 0]); busy = 0.0
    rows.sort(key=lambda r: r["at"]); end = run["t0"]
    for r in rows:
        guest = t(r, "guestLeftAtEpochMs") - t(r, "guestEnteredAtEpochMs")
        out["guest"] += guest; out["way in"] += t(r, "guestEnteredAtEpochMs") - r["at"]; out["way out"] += r["got"] - t(r, "guestLeftAtEpochMs")
        out["no crossing open"] += max(0.0, r["at"] - end); end = max(end, r["got"])
        k = ("command page " if r["page"] else "") + (r["kinds"] or "no event"); c = kinds[k]
        c[0] += 1; c[1] += guest; c[2] += r["got"] - r["at"]; c[3] += r["bytes"]; c[4] += r["patches"]; c[5] += r["effects"]
    out["no crossing open"] += max(0.0, run["t0"] + run["seen"] - end); out["crossings"] = len(rows); out["drive polls"] = sum(t(r, "drivePolls") or 0 for r in rows)
    out["all crossings"] = len(run["x"]); out["visible"] = run["seen"]
    return out, kinds
for label, runs in data.items():
    parts = [split(r) for r in runs if r["seen"] < 2900]
    if not parts: print(f"\n## {label}: no usable run"); continue
    keys = ["visible", "guest", "way in", "way out", "no crossing open", "crossings", "drive polls", "all crossings"]
    print(f"\n## {label}\n" + "\n".join(f"{k:18} first {parts[0][0][k]:7.0f}   repeats, median {median(p[0][k] for p in parts[1:] or parts):7.0f}" for k in keys))
    run = sorted(parts[1:] or parts, key=lambda p: p[0]["visible"])[len(parts[1:] or parts) // 2]
    print("one middle run, per kind: crossings, guest ms, round trip ms, bytes in, patches, effects")
    for k, c in sorted(run[1].items(), key=lambda x: -x[1][1]): print(f"  {c[0]:4} {c[1]:7.1f} {c[2]:7.1f} {c[3]:7} {c[4]:3} {c[5]:3}  {k}")
    raw = sorted([r for r in runs if r["seen"] < 2900][1:] or runs, key=lambda r: r["seen"]); raw = raw[len(raw) // 2]
    print("its crossings of 8 ms or more: start, guest, round trip, bytes, kind, drive stop")
    for r in raw["x"]:
        if r.get("t") and r["got"] - r["at"] >= 8 and r["at"] - raw["t0"] < raw["seen"]: print(f"  {r['at'] - raw['t0']:6.0f} {r['t']['guestLeftAtEpochMs'] - r['t']['guestEnteredAtEpochMs']:6.1f} {r['got'] - r['at']:6.1f} {r['bytes']:6} {'page ' if r['page'] else ''}{r['kinds'] or 'no event'} {r['t'].get('driveStopped')}")
    seen = {}
    for r in runs:
        for i in r["inv"]: seen[i["action"]] = i
    for a, i in seen.items(): print(f"  command {a}: {i['command']} B, view {i['view']} B: " + ", ".join(f"{k} {v}" for k, v in sorted(i["fields"].items(), key=lambda x: -x[1])))
