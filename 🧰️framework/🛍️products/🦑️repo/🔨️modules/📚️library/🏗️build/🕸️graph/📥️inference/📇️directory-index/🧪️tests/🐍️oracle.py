"""Independent oracle of the directory index: walks a tree with os.walk without following links, never enters a directory named in argv[2:], and prints the sorted relative directories and the sorted relative paths of every file named Cargo.toml."""
import json
import os
import sys

root, skip = sys.argv[1], set(sys.argv[2:])
directories, manifests = [], []
for base, names, files in os.walk(root, followlinks=False):
    names[:] = sorted(name for name in names if name not in skip and not os.path.islink(os.path.join(base, name)))
    relative = os.path.relpath(base, root)
    directories.append("" if relative == "." else relative.replace(os.sep, "/"))
    for name in files:
        if name == "Cargo.toml" and not os.path.islink(os.path.join(base, name)):
            manifests.append(name if relative == "." else relative.replace(os.sep, "/") + "/" + name)
print(json.dumps({"directories": sorted(directories), "manifests": sorted(manifests)}, ensure_ascii=False))
