import hashlib
import json
import os
import sys

root = sys.argv[1]
rows = {}
for directory, names, files in os.walk(root):
    names[:] = [name for name in names if name != ".git"]
    for name in files:
        path = os.path.join(directory, name)
        relative = os.path.relpath(path, root).replace(os.sep, "/")
        info = os.lstat(path)
        with open(path, "rb") as handle:
            digest = hashlib.sha256(handle.read()).hexdigest()
        rows[relative] = digest + ":" + str(info.st_mode & 0o111 != 0)
print(json.dumps(rows, ensure_ascii=False, sort_keys=True))
