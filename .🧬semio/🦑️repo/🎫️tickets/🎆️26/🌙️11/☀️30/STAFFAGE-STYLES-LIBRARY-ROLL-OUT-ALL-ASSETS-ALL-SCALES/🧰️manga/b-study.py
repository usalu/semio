"""🔎️ Prints what the realistic asset keeps at one scale (worker manga-b): the box of every view in the default pose with the shapes that touch its edges, the rest bounds of the body with the solids that touch its faces, and the parts per bone.

Usage: python3 b-study.py <slug> <scale> [--shapes] [--solids]
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
slug, scale = sys.argv[1], sys.argv[2]
d = json.load(open(os.path.join(HERE, "../🗑️generated/manga/b-eval", slug + ".json")))
s = d["scales"][scale]
print(slug, scale, "validRange", s["validRange"], "default pose", d["defaultPose"])
for state in ("pose", "rest"):
    for view, shapes in s[state]["views"].items():
        rows = []
        for e in shapes:
            pts = [p for ring in e["rings"] for p in ring]
            if e["role"] == "ground" or not pts:
                continue
            rows.append((e["id"], e["bone"], min(p[0] for p in pts), max(p[0] for p in pts), min(p[1] for p in pts), max(p[1] for p in pts), e))
        x0, x1, y0, y1 = min(r[2] for r in rows), max(r[3] for r in rows), min(r[4] for r in rows), max(r[5] for r in rows)
        near = lambda k, v: [r[0] for r in rows if abs(r[k] - v) < 0.004]
        print(f"{state:4} {view:9} x {x0:.3f}..{x1:.3f} y {y0:.3f}..{y1:.3f} | x0 {near(2, x0)[:3]} x1 {near(3, x1)[:3]} y0 {near(4, y0)[:3]} y1 {near(5, y1)[:3]}")
        if "--shapes" in sys.argv and state == "pose":
            for r in rows:
                print(f"     {r[0]:28} {r[1]:20} {r[6]['role']:8} t{r[6]['tone']:<5} {r[6]['kind']:8} x {r[2]:.3f}..{r[3]:.3f} y {r[4]:.3f}..{r[5]:.3f}")
b = s["bounds"]
print("rest bounds", [round(v, 3) for v in b["min"]], [round(v, 3) for v in b["max"]])
for axis in range(3):
    for side in ("min", "max"):
        print("   ", "xyz"[axis], side, [x["id"] for x in s["solids"] if x["bounds"] and abs(x["bounds"][side][axis] - b[side][axis]) < 0.004][:4])
if "--solids" in sys.argv:
    for x in s["solids"]:
        bb = x["bounds"]
        print(f"     {x['id']:30} {x['bone']:20} {x['kind']:9} {x['material']:18} {x['role']:8}", [round(v, 3) for v in bb["min"]], [round(v, 3) for v in bb["max"]])
