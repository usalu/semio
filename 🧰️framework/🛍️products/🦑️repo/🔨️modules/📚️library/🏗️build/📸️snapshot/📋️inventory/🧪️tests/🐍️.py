"""🔬️ Independent exact metadata oracle for the neutral snapshot fixture."""
import json
import os
import stat
import sys

root, fixture = sys.argv[1:]
with open(fixture, encoding="utf-8") as source:
    names = json.load(source)["expected"]
results = []
for name in names:
    path = os.path.join(root, name)
    try:
        info = os.lstat(path)
    except FileNotFoundError:
        continue
    target = os.readlink(path) if stat.S_ISLNK(info.st_mode) else None
    results.append([name, str(info.st_size), str(info.st_mtime_ns), str(info.st_ino), target])
print(json.dumps(results))
