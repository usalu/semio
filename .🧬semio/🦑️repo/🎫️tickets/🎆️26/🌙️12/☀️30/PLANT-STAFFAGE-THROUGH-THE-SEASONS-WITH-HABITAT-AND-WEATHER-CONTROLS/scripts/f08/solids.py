"""🧱️ solids.py <asset> [scale]: the authored solids of a plant at a scale (id, kind, bone, material, place, size) and the shape ids of its drawings."""
import json, sys
from collections import Counter
a = json.load(open(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/{sys.argv[1]}/🔣️.json"))
a = a.get("asset", a)
scale = sys.argv[2] if len(sys.argv) > 2 else "50"
v = a["volumes"][scale]
print(a.get("dimensions"), v["status"], len(v.get("body", [])))
for s in v.get("body", []):
    t = (s.get("transform") or {})
    size = s.get("radii") or ([s.get("r0"), s.get("r1")] if s["kind"] == "capsule" else "")
    print(s["id"], s["kind"], s["bone"], s.get("material"), "t", [round(x, 2) for x in t.get("translation", [])], "s", [round(x, 2) for x in t.get("scale", [])] if t.get("scale") else "", size, s.get("tags", ""))
print(Counter(s.get("material") for s in v.get("body", [])))
