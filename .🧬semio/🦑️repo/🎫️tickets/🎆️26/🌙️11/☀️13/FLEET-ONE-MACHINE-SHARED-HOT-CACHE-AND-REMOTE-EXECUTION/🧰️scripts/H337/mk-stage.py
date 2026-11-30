"""Builds stage.json and base/ of a stage from its tree: bases are the live hashes of the files the tree changes (or, with CUM=<proof tree dir>, the bytes of the stage chain before it). usage: [CUM=dir] mk-stage.py <stage-dir> <id> <title> [after...]"""
import hashlib, json, os, shutil, sys
stage, sid, title, *after = sys.argv[1:]
live = "/Users/ueli/Documents/semio"
tree = os.path.join(stage, "tree")
bases = {}
shutil.rmtree(os.path.join(stage, "base"), ignore_errors=True)
for top, _, files in os.walk(tree):
    for name in files:
        rel = os.path.relpath(os.path.join(top, name), tree)
        path = os.path.join(live, rel)
        if os.environ.get("CUM") and os.path.exists(os.path.join(os.environ["CUM"], "tree", rel)):
            path = os.path.join(os.environ["CUM"], "tree", rel)
        if os.path.exists(path):
            data = open(path, "rb").read()
            digest = hashlib.sha256(data).hexdigest()
            bases[rel] = digest
            os.makedirs(os.path.join(stage, "base"), exist_ok=True)
            open(os.path.join(stage, "base", digest), "wb").write(data)
doc = {"version": 1, "id": sid, "lane": "H337", "title": title, "bases": dict(sorted(bases.items())), "deletes": []}
if after: doc["after"] = after
assert len(title) <= 200
json.dump(doc, open(os.path.join(stage, "stage.json"), "w"), ensure_ascii=False, indent=1)
print(len(bases), "bases")
