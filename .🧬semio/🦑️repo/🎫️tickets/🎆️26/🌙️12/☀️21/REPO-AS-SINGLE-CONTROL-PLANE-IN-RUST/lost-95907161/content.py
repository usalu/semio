#!/usr/bin/python3 -I
"""⚖️ Per file the commit changed: exact or near return to an older blob, the lines it dropped and whether the tree has them today."""
import collections, json, os, re, subprocess, sys

OUT = sys.argv[1]
files = json.load(open(f"{OUT}/files.json"))
cat = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
cache = {}

def lines(blob):
    if blob is None: return collections.Counter()
    if blob not in cache:
        cat.stdin.write(f"{blob}\n".encode()); cat.stdin.flush()
        header = cat.stdout.readline().split()
        body = cat.stdout.read(int(header[2]) + 1)[:-1] if len(header) == 3 else b""
        text = "" if b"\0" in body[:4000] or len(body) > 3_000_000 else body.decode("utf-8", "replace")
        cache[blob] = collections.Counter(line.strip() for line in text.split("\n") if len(line.strip()) >= 12)
        if len(cache) > 4000: cache.pop(next(iter(cache)))
    return cache[blob]

def size(counter): return sum(counter.values())

def similarity(left, right):
    total = size(left) + size(right)
    return 2 * size(left & right) / total if total else 0.0

result = {}
for number, (path, row) in enumerate(files.items()):
    if number % 500 == 0: print(number, "of", len(files), file=sys.stderr)
    good, lossy = lines(row["good"]), lines(row["lossy"])
    dropped, gained = good - lossy, lossy - good
    if size(dropped) < 3 and row["lossy"] is not None: continue
    exact = row["lossy"] in row["older"]
    nearest, score, returned = None, 0.0, 0
    for blob in row["older"]:
        older = lines(blob)
        back = size(gained & older)
        near = similarity(lossy, older)
        if (back, near) > (returned, score): nearest, score, returned = blob, near, back
    share = returned / size(gained) if size(gained) else 0.0
    to_good = similarity(lossy, good)
    kind = "deleted" if row["lossy"] is None else "exact" if exact else "near" if (score > to_good and score > 0.9) else "partial" if (share >= 0.6 and returned >= 5 and size(dropped) >= 5) else "developed"
    if kind == "developed" and "--all" not in sys.argv: continue
    result[path] = {**{key: row[key] for key in ("good", "lossy")}, "kind": kind, "nearest": nearest, "dropped": sorted(dropped.elements()), "gained": size(gained), "returned": returned}
json.dump(result, open(f"{OUT}/suspicious.json", "w"), ensure_ascii=False)
print(len(files), "files;", dict(collections.Counter(row["kind"] for row in result.values())))
