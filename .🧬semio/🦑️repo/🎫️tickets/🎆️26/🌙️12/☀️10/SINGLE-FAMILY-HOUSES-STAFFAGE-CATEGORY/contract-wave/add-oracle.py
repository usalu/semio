"""Atomically add oracle entries to the staffage oracle registry: python3 add-oracle.py entry.json [entry2.json ...]. Re-reads the registry, skips ids already present, writes back in one step."""
import json, os, sys, tempfile
REG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
with open(REG, encoding="utf-8") as f:
    reg = json.load(f)
ids = {o["id"] for o in reg["oracles"]}
for path in sys.argv[1:]:
    entry = json.load(open(path, encoding="utf-8"))
    if entry["id"] in ids:
        print("exists", entry["id"]); continue
    reg["oracles"].append(entry); ids.add(entry["id"]); print("added", entry["id"])
fd, tmp = tempfile.mkstemp(dir=os.path.dirname(REG))
with os.fdopen(fd, "w", encoding="utf-8") as f:
    json.dump(reg, f, indent=2, ensure_ascii=False); f.write("\n")
os.replace(tmp, REG)
