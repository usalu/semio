#!/usr/bin/env python3
"""Builds stage.json and base/ of one FF1 stage: mkstage.py <stage> <id> <title> <bases.json>; bases.json maps every tree path to the file that holds its base bytes (live, or a chain predecessor's tree file) or null for a new file."""
import hashlib, json, os, shutil, sys, tempfile

stage, ident, title, spec = sys.argv[1:5]
assert len(title) <= 200, len(title)
bases = json.load(open(spec, encoding="utf-8"))
tree = os.path.join(stage, "tree")
paths = sorted(os.path.relpath(os.path.join(r, f), tree) for r, _, fs in os.walk(tree) for f in fs)
assert sorted(bases) == paths, (set(bases) ^ set(paths))
assert len(paths) <= int(os.environ.get("MAXFILES", "20")), len(paths)
os.makedirs(os.path.join(stage, "base"), exist_ok=True)
out = {}
for path in paths:
    source = bases[path]
    if source is None:
        out[path] = None
        continue
    data = open(source, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    target = os.path.join(stage, "base", digest)
    if not os.path.exists(target):
        handle, temp = tempfile.mkstemp(dir=os.path.join(stage, "base"))
        os.write(handle, data); os.close(handle); os.replace(temp, target)
    out[path] = digest
doc = {"version": 1, "id": ident, "lane": "FF1", "title": title, "bases": out, "deletes": []}
handle, temp = tempfile.mkstemp(dir=stage)
os.write(handle, (json.dumps(doc, ensure_ascii=False, indent=1) + "\n").encode()); os.close(handle); os.replace(temp, os.path.join(stage, "stage.json"))
print(len(paths), "files")
