"""🐍️ Oracle: every file below a folder with its content, walked by Python."""
import json, os, sys

root, folder = sys.argv[1], sys.argv[2]
found = {}
for directory, _, files in os.walk(os.path.join(root, folder)):
    for name in files:
        path = os.path.join(directory, name)
        with open(path, encoding="utf-8") as handle:
            found[os.path.relpath(path, root).replace(os.sep, "/")] = handle.read()
print(json.dumps(found))
