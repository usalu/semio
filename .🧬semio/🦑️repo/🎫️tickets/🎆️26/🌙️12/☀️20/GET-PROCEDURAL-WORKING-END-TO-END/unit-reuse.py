# 🔎️ Hits and misses of one component lane's unit cache since a wall-clock time, read-only: python3 -I unit-reuse.py HH:MM
import collections, glob, json, os, sys, time

since = time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + sys.argv[1], "%Y-%m-%d %H:%M")) * 1000
for journal in glob.glob(os.path.expanduser("~/.l/*/x/*/m/u/y/lookups.jsonl")):
    rows = []
    for line in open(journal, encoding="utf-8", errors="replace"):
        try:
            rows.append(json.loads(line))
        except ValueError:
            pass
    earlier = {row["crate"]: row for row in rows if row["atMs"] < since}
    window = [row for row in rows if row["atMs"] >= since]
    print(journal, dict(collections.Counter(row["outcome"] for row in window)))
    causes = collections.Counter()
    for row in window:
        if row["outcome"] != "miss":
            continue
        before = earlier.get(row["crate"])
        names = set(row["components"]) | set(before["components"] if before else ())
        causes["never built in this lane" if before is None else ", ".join(sorted(name for name in names if row["components"].get(name) != before["components"].get(name))) or "same inputs, entry gone"] += 1
    for cause, count in causes.most_common(10):
        print(f"  {count:4d} missed: {cause}")
