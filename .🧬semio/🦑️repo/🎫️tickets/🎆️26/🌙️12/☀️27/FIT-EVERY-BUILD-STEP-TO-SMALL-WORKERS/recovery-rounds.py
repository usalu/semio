"""⏱️ Counts in the run logs of the last hours which commands ran the disk collectors, how long each collector took and what it freed. Reads only. Usage: recovery-rounds.py <hours>"""
import collections, json, os, re, sys, time
R = os.path.expanduser("~/Documents/semio/.cache/f/runs/"); hours = float(sys.argv[1]); since = time.strftime("%Y%m%dT%H%M%S", time.gmtime(time.time() - hours * 3600))
begin, end, need = re.compile(rb"Starting collector ([a-z-]+)"), re.compile(rb"Collector ([a-z-]+) freed ([\d.]+) (B|KiB|MiB|GiB)"), re.compile(rb"Partition (\S+) has ([\d.]+) GiB free, below the ([\d.]+) GiB")
size = {b"B": 0, b"KiB": 2 ** -20, b"MiB": 2 ** -10, b"GiB": 1}; runs = rounds = 0; each = collections.defaultdict(lambda: [0, 0.0]); kinds = collections.Counter(); all_kinds = collections.Counter(); rows = []; big = 0
stop = time.time() + 50
for name in sorted(os.listdir(R), reverse=True):
    if name < since: break
    if time.time() > stop: print("STOPPED at", name, "time is up"); break
    try:
        meta = json.load(open(R + name + "/run.json")); data = open(R + name + "/output.log", "rb").read(8_000_000)
    except (OSError, ValueError): continue
    runs += 1; words = [w for w in str(meta.get("command", "")).split() if not w.startswith("--")][:3]; kind = " ".join(words); all_kinds[kind] += 1
    started = begin.findall(data)
    if not started: continue
    rounds += 1; kinds[kind] += 1; got = 0.0
    for c, n, u in end.findall(data): each[c.decode()][0] += 1; each[c.decode()][1] += float(n) * size[u]; got += float(n) * size[u]
    rows.append((name, kind, len(started), b"land-overlays" in started, round(got, 2), [m[1].decode() + "<" + m[2].decode() for m in need.finditer(data)][:1], (meta.get("endedAtMs") or 0) - (meta.get("startedAtMs") or 0)))
print("runs read", runs, "| with collectors", rounds); print("kinds with collectors", kinds.most_common(12)); print("all kinds", all_kinds.most_common(12))
for c, (n, g) in sorted(each.items(), key=lambda x: -x[1][0]): print(f"  {c}: {n} times, {g:.2f} GiB")
for r in rows[:14]: print(r)
