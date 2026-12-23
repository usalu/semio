"""🗂️ Turns a plain stage (mirrored new files beside base/ copies of the live originals) into a `repo land` changeset in a new folder, refusing when a live file no longer equals its base copy. Run from the checkout root: python3 -I <this file> <plain-stage> <new-stage>."""
import hashlib
import json
import os
import shutil
import sys

source, target = sys.argv[1], sys.argv[2]
if os.path.exists(target):
    sys.exit(f"{target} exists")
bases = {}
files = []
for folder, names, entries in os.walk(source):
    if folder == source:
        names[:] = [name for name in names if name != "base"]
    for entry in entries:
        path = os.path.relpath(os.path.join(folder, entry), source)
        if os.sep not in path or entry == ".DS_Store" or "__pycache__" in path:
            print("skipped", path)
            continue
        files.append(path)
for path in sorted(files):
    original = os.path.join(source, "base", path)
    if os.path.exists(path) != os.path.exists(original) or (os.path.exists(path) and open(path, "rb").read() != open(original, "rb").read()):
        sys.exit(f"live differs from base: {path}")
    bases[path] = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None
for path in bases:
    for half, origin in (("tree", os.path.join(source, path)), ("base", path)):
        if os.path.exists(origin):
            destination = os.path.join(target, half, path)
            os.makedirs(os.path.dirname(destination), exist_ok=True)
            shutil.copyfile(origin, destination)
with open(os.path.join(target, "stage.json"), "w", encoding="utf-8") as handle:
    name = os.path.basename(os.path.normpath(target))
    json.dump({"version": 1, "id": name, "lane": "fleet-cache-hits", "title": name, "bases": bases, "deletes": []}, handle, ensure_ascii=False, indent=2)
print(len(bases), "files", sum(base is None for base in bases.values()), "new")
