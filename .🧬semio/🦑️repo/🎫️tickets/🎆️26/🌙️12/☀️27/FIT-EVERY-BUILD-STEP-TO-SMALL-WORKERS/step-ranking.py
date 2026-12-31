"""📏️ Ranks measured compile units by memory times wall time summed over runs, by peak and by class; reads telemetry and guard alarms only. usage: step-ranking.py <days> [rows]"""
import collections, glob, json, os, sys, time
days, rows = float(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 25
since = (time.time() - days * 86400) * 1000
units = collections.defaultdict(lambda: [0, 0, 0., 0., 0, 0, 0]); classes = collections.defaultdict(lambda: [0, 0., 0., 0, 0, 0, 0]); peaks = []; first = 9e15; shapes = collections.Counter()
for path in glob.glob(".cache/b/r/m/build-telemetry/units-*.jsonl"):
    for line in open(path, errors="replace"):
        try: r = json.loads(line)
        except ValueError: continue
        at = r.get("atMs", 0)
        if at < since or not r.get("key"): continue
        first = min(first, at); m = r.get("peakRssBytes", 0) / 1048576; w = r.get("wallMs", 0) / 1000; shapes[tuple(sorted(r))] += 1
        peaks.append(m); parts = r["key"].split("|"); kind = parts[1] + "|" + parts[-1]
        for row, name in ((units[r["key"]], 0),):
            row[0] = max(row[0], m); row[1] += 1; row[2] += w; row[3] += m * w / 1024 / 60; row[4] = max(row[4], r.get("lines", 0)); row[5] += r.get("cpuMs", 0) / 1000; row[6] = max(row[6], r.get("outputBytes", 0) / 1048576)
        c = classes[kind]; c[0] += 1; c[1] += w; c[2] += m * w / 1024 / 60; c[3] = max(c[3], m); c[4] += m > 1024; c[5] += m > 2048; c[6] += r.get("cpuMs", 0) / 1000
peaks.sort(); n = len(peaks)
print(f"runs {n}, units {len(units)}, since {time.strftime('%d %b %H:%M', time.localtime(first / 1000))}; median {peaks[n//2]:.0f}, 90% {peaks[n*9//10]:.0f}, 99% {peaks[n*99//100]:.0f}, max {peaks[-1]:.0f} MB; above 1024: {sum(p>1024 for p in peaks)}, above 2048: {sum(p>2048 for p in peaks)}")
print("shapes", shapes.most_common(3))
print("\nclass | runs | wall h | cpu h | GB-min | max MB | >1024 | >2048")
for k, c in sorted(classes.items(), key=lambda x: -x[1][2])[:14]: print(f"{k} | {c[0]} | {c[1]/3600:.1f} | {c[6]/3600:.1f} | {c[2]:.0f} | {c[3]:.0f} | {c[4]} | {c[5]}")
line = lambda k, v: print(f"{v[0]:.0f} | {v[1]} | {v[2]:.0f} | {v[5]:.0f} | {v[3]:.0f} | {v[4]} | {v[6]:.0f} | {k}")
for title, key in (("GB-minutes", 3), ("peak", 0), ("cpu", 5)):
    print(f"\nby {title}: peak MB | runs | wall s | cpu s | GB-min | lines | output MB | unit")
    for k, v in sorted(units.items(), key=lambda x: -x[1][key])[:rows]: line(k, v)
