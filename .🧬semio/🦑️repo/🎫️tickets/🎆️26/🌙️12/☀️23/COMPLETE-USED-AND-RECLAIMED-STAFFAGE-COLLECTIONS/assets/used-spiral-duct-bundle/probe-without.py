"""🔬️ Writes a copy of the candidate without the solids and shapes whose ids start with the given prefixes, to find which part a measured rule objects to: `python3 probe-without.py strap,wedge`.

@see ./author-used-spiral-duct-bundle.py
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TARGET = HERE.parent.parent / "🗑️generated" / "used-spiral-duct-bundle-probe" / "🔣️.json"
document = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))
asset = document["asset"]
prefixes = tuple(sys.argv[1].split(","))
for scale in ("50", "100", "200", "500"):
    volume = asset["volumes"][scale]
    gone = {s["id"] for s in volume["body"] if s["id"].startswith(prefixes)}
    volume["body"] = [s for s in volume["body"] if s["id"] not in gone]
    for name in ("thermal", "structure"):
        volume[name] = [s for s in volume[name] if s.get("of") not in gone and not s["id"][3:].startswith(prefixes)]
    geometry = asset["representations"][scale]["geometry"]
    for view in geometry:
        geometry[view] = [s for s in geometry[view] if not s["id"].startswith(prefixes)]
TARGET.write_text(json.dumps(document, ensure_ascii=False), encoding="utf-8")
