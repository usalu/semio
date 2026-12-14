"""🔎 Lists the authored shapes of one view of an asset file compactly: id, bone, role, kind, fill, pen and the box of its own coordinates (bone frame). Usage: python3 shapes.py <asset json> <scale> <view> [id regex] [bone regex]"""
import json, re, sys

path, scale, view = sys.argv[1:4]
want = re.compile(sys.argv[4] if len(sys.argv) > 4 else ".")
bone = re.compile(sys.argv[5] if len(sys.argv) > 5 else ".")
asset = json.load(open(path, encoding="utf-8"))["asset"]
for s in asset["representations"][scale]["geometry"][view]:
    if not want.search(s["id"]) or not bone.search(s.get("bone", "")):
        continue
    if s["kind"] == "rect":
        box = (s["x"], s["x"] + s["w"], s["y"], s["y"] + s["h"])
    elif s["kind"] == "ellipse":
        box = (s["cx"] - s["rx"], s["cx"] + s["rx"], s["cy"] - s["ry"], s["cy"] + s["ry"])
    elif "points" in s:
        xs, ys = [p[0] for p in s["points"]], [p[1] for p in s["points"]]
        box = (min(xs), max(xs), min(ys), max(ys))
    else:
        box = (0, 0, 0, 0)
    rest = {k: v for k, v in s.items() if k not in ("id", "bone", "role", "kind", "points", "x", "y", "w", "h", "cx", "cy", "rx", "ry", "region", "material", "tone", "filled", "closed")}
    print(f'{s["id"]:26} {s.get("bone",""):12} {s["role"]:7} {s["kind"]:7} fill {str(s.get("filled")):5} closed {str(s.get("closed","")):5} x {box[0]:.4f}..{box[1]:.4f} y {box[2]:.4f}..{box[3]:.4f} {json.dumps(rest, ensure_ascii=False)[:150]}')
