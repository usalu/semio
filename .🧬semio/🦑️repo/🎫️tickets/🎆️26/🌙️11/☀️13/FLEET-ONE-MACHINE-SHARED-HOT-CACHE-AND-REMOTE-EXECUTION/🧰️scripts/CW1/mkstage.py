import hashlib, json, os, shutil, sys
live = "/Users/ueli/Documents/semio"
stage, sid, lane, title = sys.argv[1:5]
after = sys.argv[5:] 
assert stage.startswith("/Users/ueli/semio-wave-sp/1206/CW1/") and len(title) <= 200
tree = os.path.join(stage, "tree"); base = os.path.join(stage, "base")
shutil.rmtree(base, ignore_errors=True); os.makedirs(base)
bases = {}
for d, _, names in os.walk(tree):
    for n in names:
        rel = os.path.relpath(os.path.join(d, n), tree)
        p = os.path.join(live, rel)
        if os.path.isfile(p):
            data = open(p, "rb").read(); h = hashlib.sha256(data).hexdigest()
            open(os.path.join(base, h), "wb").write(data); bases[rel] = h
        else:
            bases[rel] = None
doc = {"version": 1, "id": sid, "lane": lane, "title": title, "bases": dict(sorted(bases.items())), "deletes": []}
open(os.path.join(stage, "stage.json"), "w", encoding="utf8").write(json.dumps(doc, ensure_ascii=False, indent=2) + "\n")
print(sid, len(bases), "files;", sum(v is None for v in bases.values()), "new")
