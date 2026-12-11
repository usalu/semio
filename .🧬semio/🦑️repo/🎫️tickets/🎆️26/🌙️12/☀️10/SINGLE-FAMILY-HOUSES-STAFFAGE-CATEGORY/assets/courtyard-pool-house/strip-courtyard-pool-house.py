"""✂️ Writes a diagnostic copy of the probe document without the solids and shapes whose ids start with one of the given prefixes: `python3 strip-courtyard-pool-house.py <out-folder-name> <prefix> [...]`."""
import json, os, sys

here = os.path.dirname(os.path.abspath(__file__))
doc = json.load(open(os.path.join(here, "🗑️generated", "courtyard-pool-house-probe", "🔣️.json")))
name, prefixes = sys.argv[1], tuple(sys.argv[2:])
gone = lambda i: i.startswith(prefixes)
for rep in doc["asset"]["representations"].values():
    for view, shapes in rep["geometry"].items():
        rep["geometry"][view] = [s for s in shapes if not gone(s["id"])]
for volume in doc["asset"]["volumes"].values():
    volume["body"] = [s for s in volume["body"] if not gone(s["id"])]
    volume["thermal"] = [s for s in volume["thermal"] if not gone(s["of"])]
    volume["structure"] = [s for s in volume["structure"] if not gone(s["of"])]
os.makedirs(os.path.join(here, "🗑️generated", name), exist_ok=True)
json.dump(doc, open(os.path.join(here, "🗑️generated", name, "🔣️.json"), "w"), ensure_ascii=False)
