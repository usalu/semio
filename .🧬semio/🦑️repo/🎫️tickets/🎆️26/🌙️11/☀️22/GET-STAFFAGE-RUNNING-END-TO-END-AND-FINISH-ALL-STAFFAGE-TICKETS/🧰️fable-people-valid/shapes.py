"""🔎 The drawn shapes a gap finding names, in short: `python3 shapes.py <id> <scale> <shape id>…` prints per view the kind, bone, z, pen and geometry of each named shape of the catalog file (points cut to the first twelve)."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.join(HERE.split("/.🧬semio/")[0], "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans")
ident, scale, *names = sys.argv[1:]
path = ident if ident.endswith(".json") else os.path.join(CATALOG, ident, "🔣️.json")
asset = json.load(open(path, encoding="utf8"))["asset"]
rep = asset["representations"][scale]
print("pens", rep["pens"])
for view in ("elevation", "front", "plan"):
    for shape in rep["geometry"][view]:
        if shape["id"] in names:
            rest = {k: v for k, v in shape.items() if k not in ("id", "role", "filled", "tone", "region", "material", "closed", "hatch", "title")}
            if "points" in rest and len(rest["points"]) > 12:
                rest["points"] = rest["points"][:12] + [f"… {len(shape['points'])} points"]
            print(view, shape["id"], json.dumps(rest, ensure_ascii=False)[: int(os.environ.get("W", "420"))])
