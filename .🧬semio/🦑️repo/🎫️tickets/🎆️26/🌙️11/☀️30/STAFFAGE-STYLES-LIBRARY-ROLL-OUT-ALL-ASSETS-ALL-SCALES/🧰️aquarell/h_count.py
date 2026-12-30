"""🧮 Shapes and solids of one house per scale against the ceiling of 75 / 60 / 40 % of its 1:50 sheet: `python3 h_count.py <slug> [ids]`; with `ids` the names at every scale above its ceiling."""
import json, os, sys
from board import CATALOG

slug = sys.argv[1]
d = json.load(open(os.path.join(CATALOG, "🏠️houses", slug, "🎭️styles", "aquarell", "🔣️.json"), encoding="utf-8"))["rendition"]
lists = {s: {"model": d["volumes"][s]["body"], **d["representations"][s]["geometry"]} for s in ("50", "100", "200", "500")}
for s, share in (("50", 1), ("100", 0.75), ("200", 0.6), ("500", 0.4)):
    row = {k: (len(v), int(share * len(lists["50"][k]))) for k, v in lists[s].items()}
    print("1:" + s, "  ".join(f"{k} {a}/{b}{' OVER' if a > b else ''}" for k, (a, b) in row.items()))
    if len(sys.argv) > 2:
        for k, (a, b) in row.items():
            if a > b: print("   ", k, a - b, "too many:", " ".join(x["id"] for x in lists[s][k]))
