import json, sys
from pathlib import Path
before = json.loads(Path(sys.argv[1]).read_text())
after = json.loads(Path(sys.argv[2]).read_text())
def keyed(rows):
    return {row["id"]: row for row in rows}
a = keyed(before["manifest"]["apps"])
b = keyed(after["manifest"]["apps"])
print("apps added", sorted(b.keys() - a.keys()), "removed", sorted(a.keys() - b.keys()))
for app in sorted(a.keys() & b.keys()):
    changes = []
    for key in ("actions", "commands"):
        left, right = keyed(a[app].get(key, [])), keyed(b[app].get(key, []))
        added, removed = sorted(right.keys() - left.keys()), sorted(left.keys() - right.keys())
        modified = sorted(item for item in left.keys() & right.keys() if left[item] != right[item])
        if added or removed or modified:
            changes.append((key, added, removed, modified))
    if changes:
        print(app, changes)
