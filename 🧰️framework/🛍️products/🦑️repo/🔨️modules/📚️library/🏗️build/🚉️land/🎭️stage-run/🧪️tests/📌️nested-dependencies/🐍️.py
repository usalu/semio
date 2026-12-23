"""🐍️ Resolves each expected package file of an overlay with `os.path.realpath`, the oracle of the nested dependency binding."""
import json, os, sys

fixture, live, overlay = sys.argv[1:4]
with open(fixture, encoding="utf-8") as handle:
    data = json.load(handle)
roots = {"live": os.path.realpath(live), "overlay": os.path.realpath(overlay)}
rows = {}
for name in data["expected"]:
    real = os.path.realpath(os.path.join(overlay, data["folder"], "node_modules", name))
    tree = next(key for key, root in roots.items() if real.startswith(root + os.sep))
    rows[name] = {"tree": tree, "path": os.path.relpath(real, roots[tree]).replace(os.sep, "/")}
print(json.dumps(rows))
