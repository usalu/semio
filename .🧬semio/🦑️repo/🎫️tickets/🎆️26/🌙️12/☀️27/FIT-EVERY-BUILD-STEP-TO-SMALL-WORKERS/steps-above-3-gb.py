"""📏️ Ranked measured memory peaks above a limit: compile units (unit telemetry), processes the memory guard named (alarms) and the learned peaks of whole operations. Reads only. usage: steps-above-3-gb.py <megabytes> <days>"""
import collections, glob, json, os, sys, time
limit, days = float(sys.argv[1]), float(sys.argv[2]); since = (time.time() - days * 86400) * 1000
day = lambda ms: time.strftime("%d %b %H:%M", time.localtime(ms / 1000)); home = os.path.expanduser("~")
units = {}
for path in glob.glob(".cache/b/r/m/build-telemetry/units-*.jsonl"):
    for line in open(path, errors="replace"):
        try: r = json.loads(line)
        except ValueError: continue
        m = r.get("peakRssBytes", 0) / 1e6
        if r.get("atMs", 0) >= since and m > units.get(r["key"], (0,))[0]: units[r["key"]] = (m, r["atMs"], r.get("wallMs", 0) / 1000)
print(f"units seen {len(units)}, above {limit:.0f} MB: {sum(v[0] > limit for v in units.values())}; ten largest:")
for k, v in sorted(units.items(), key=lambda x: -x[1][0])[:10]: print(f"  {v[0]:6.0f} MB {v[2]:5.0f} s {day(v[1])} {k}")
seen = collections.defaultdict(lambda: [0, 0, 0, ""])
for line in open(home + "/Library/Caches/semio/host-capacity/warden/alarms.jsonl", errors="replace"):
    try: r = json.loads(line)
    except ValueError: continue
    if r.get("atMs", 0) < since: continue
    k = (r.get("ceiling") or {}).get("unit") or r.get("kind", "?") + " " + r.get("owner", "")[-90:]
    row = seen[k]; row[1] += 1; row[3] = r.get("action", "")
    if r.get("megabytes", 0) > row[0]: row[0] = r["megabytes"]; row[2] = r["atMs"]
print("guard alarms:")
for k, v in sorted(seen.items(), key=lambda x: -x[1][0]):
    if v[0] > limit: print(f"  {v[0]:6.0f} MB {v[1]:3d} times, largest {day(v[2])}, last action {v[3]}: {k}")
