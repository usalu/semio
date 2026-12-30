"""📜️ Collects every put of the paths the replica rolled back on this machine from the store's journals. Read only. usage: python3 lost-history.py <lost.json> <out.json>"""
import collections, glob, json, os, sys
store = "/Volumes/semio-store/v1/origins"
wanted = set(json.load(open(sys.argv[1])))
rows = collections.defaultdict(list)
count = 0
for segment in sorted(glob.glob(f"{store}/*/segments/[0-9]*.jsonl")):
    for line in open(segment, "rb"):
        count += 1
        if b'"put"' not in line and b'"delete"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        if event.get("path") in wanted: rows[event["path"]].append({key: event.get(key) for key in ("hlc", "operation", "sha256", "base")})
for events in rows.values(): events.sort(key=lambda event: event["hlc"])
json.dump(rows, open(sys.argv[2], "w"), ensure_ascii=False)
print(count, "events,", len(rows), "of", len(wanted), "paths")
