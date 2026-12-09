"""Independent oracle of the admission retention: reads {"nowMs","retentionMs","temporaryMs","maximumBytes","files":[{"name","bytes","mtimeMs"}]} on stdin and prints the names that are removed, in order."""
import json, sys

v = json.load(sys.stdin)
removed, kept = [], []
for f in v["files"]:
    limit = v["retentionMs"] if f["name"].endswith(".json") else v["temporaryMs"]
    if v["nowMs"] - f["mtimeMs"] > limit:
        removed.append(f["name"])
    else:
        kept.append(f)
total = sum(f["bytes"] for f in kept)
for f in sorted(kept, key=lambda f: (f["mtimeMs"], f["name"])):
    if total <= v["maximumBytes"]:
        break
    removed.append(f["name"])
    total -= f["bytes"]
print(json.dumps(removed))
