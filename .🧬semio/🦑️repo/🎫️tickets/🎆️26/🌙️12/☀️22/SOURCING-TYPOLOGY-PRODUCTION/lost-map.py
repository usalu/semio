"""🧺️ Maps the replica's kept bytes (`.cache/f/lost`) to their recorded paths and lists the versions of each path next to the live file. Read only. usage: python3 lost-map.py <out.json>"""
import collections, hashlib, json, os, sys, time
root = "/Users/ueli/Documents/semio"
lost = f"{root}/.cache/f/lost"
sha = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
rows, bare = collections.defaultdict(list), 0
for entry in os.listdir(lost):
    note = f"{lost}/{entry}/.lost.json"
    if not os.path.isfile(note):
        bare += 1
        continue
    record = json.load(open(note))
    kept = f"{lost}/{entry}/{record['name']}"
    if not os.path.isfile(kept): continue
    rows[record["path"]].append({"file": kept, "kept": os.stat(note).st_mtime, "mtime": os.stat(kept).st_mtime, "sha": sha(kept), "bytes": record["bytes"], "winner": record.get("hlc", "")})
out = {}
for path, versions in rows.items():
    live = f"{root}/{path}"
    out[path] = {"live": {"sha": sha(live), "mtime": os.stat(live).st_mtime} if os.path.isfile(live) else None, "versions": sorted(versions, key=lambda row: row["mtime"])}
json.dump(out, open(sys.argv[1], "w"), ensure_ascii=False, indent=1)
print(len(out), "paths,", bare, "entries without a note")
