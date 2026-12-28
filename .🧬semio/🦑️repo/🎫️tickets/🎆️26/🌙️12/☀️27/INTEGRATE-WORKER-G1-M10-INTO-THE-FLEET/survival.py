"""🧬️ For every written-back file that changed again since: which lines this Mac had added over the peers' head are no longer in the present file, and who wrote the present version."""
import collections, difflib, glob, hashlib, json, os
B = "/Users/ueli/semio-g1-m10-integration-2026-12-27/"; blobs = "/Volumes/semio-store/v1/blobs/"
read = lambda path: open(path, encoding="utf8", errors="replace").read() if os.path.exists(path) else None
rows = [row for row in map(json.loads, open(B + "rows-final.jsonl")) if row["class"] in ("local-edit", "local-new", "clash", "clash-new")]
report = []
for row in rows:
    path = row["path"]; wanted = read(B + "clash-final/merged/" + path) if row["class"].startswith("clash") else read(B + "keep/local/" + path); now = read(path)
    if wanted is None or now is None or now == wanted or path.endswith((".lock", ".jsonl")): continue
    head = read(blobs + row["head"][:2] + "/" + row["head"]) if row["head"] else ""
    lines = lambda text: collections.Counter(line.strip() for line in text.split("\n") if len(line.strip()) > 3)
    gone = (lines(wanted) - lines(head)) - lines(now); added = sum((lines(wanted) - lines(head)).values())
    report.append((sum(gone.values()), added, path, row["class"], [line[:110] for line in list(gone)[:3]]))
report.sort(key=lambda item: -item[0])
print("changed again", len(report), "with every line of ours", sum(item[0] == 0 for item in report))
json.dump(report, open(B + "survival.json", "w"), ensure_ascii=False)
for gone, added, path, kind, sample in report[:60]:
    if gone: print(f"{gone}/{added}", kind, path[-105:], sample[:1])
