"""🪟️ Lists, per tiny window of an elevation drawing, every other shape with a vertical edge strictly inside the pane: `python3 window-strokes.py <json> <scale> <drawing>`."""
import json, re, sys


def edges(sh):
    """📏️ The vertical edges of a shape as (x, y0, y1)."""
    k = sh["kind"]
    if k == "rect": return [(sh["x"], sh["y"], sh["y"] + sh["h"]), (sh["x"] + sh["w"], sh["y"], sh["y"] + sh["h"])]
    pts = sh.get("points")
    if k == "path":
        nums = [float(v) for v in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", sh["d"])]
        pts = list(zip(nums[0::2], nums[1::2])) if not re.search(r"[AaCcQqHhVv]", sh["d"]) else []
    if not pts: return []
    return [(a[0], min(a[1], b[1]), max(a[1], b[1])) for a, b in zip(pts, pts[1:] + pts[:1]) if abs(a[0] - b[0]) < 1e-9 and abs(a[1] - b[1]) > 1e-9]


doc = json.load(open(sys.argv[1]))["asset"]
dr = next(d for d in doc["representations"][sys.argv[2]]["drawings"] if d["id"] == sys.argv[3])
wins = [s for s in dr["geometry"] if s["kind"] == "rect" and s.get("role") == "glazing" and abs(s["w"] - 0.5) < 1e-6 and abs(s["h"] - 0.5) < 1e-6]
total = 0
for w in sorted(wins, key=lambda s: (-s["y"], s["x"])):
    hits = [(s["id"], s.get("z"), round(x, 3)) for s in dr["geometry"] if s is not w for (x, y0, y1) in edges(s) if w["x"] + 1e-6 < x < w["x"] + 0.5 - 1e-6 and y0 < w["y"] + 0.5 - 1e-6 and y1 > w["y"] + 1e-6]
    total += len(hits)
    print(w["id"], round(w["x"], 3), round(w["y"], 3), w.get("z"), hits)
print(len(wins), "windows,", total, "vertical edges inside panes")
