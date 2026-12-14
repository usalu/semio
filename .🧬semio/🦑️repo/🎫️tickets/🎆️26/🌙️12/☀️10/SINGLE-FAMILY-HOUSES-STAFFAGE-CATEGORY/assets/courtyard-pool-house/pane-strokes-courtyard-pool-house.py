"""🔎 Checks the tiny window panes of the candidate document (or of the file given as first argument) in every drawing and standard view: counts the tiny holes left in filled wall faces (through such a hole the shapes behind the wall show inside the pane) and the panes painted before their wall face (the wall would cover them)."""
import json
import os
import re
import sys

path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json")
asset = json.load(open(path, encoding="utf-8"))["asset"]


def rings(shape):
    kind = shape.get("kind")
    if kind == "poly":
        return [shape["points"]]
    if kind == "path":
        return [[(float(a), float(b)) for a, b in re.findall(r"[ML] (-?[\d.]+) (-?[\d.]+)", ring)] for ring in shape["d"].split("Z") if ring.strip()]
    if kind == "loft":
        return [[(s["at"][0] + i * s["rx"], s["at"][1] + j * s["ry"]) for s in shape["sections"] for i, j in ((-1, -1), (1, 1))]]
    if kind == "rect":
        return [[(shape["x"], shape["y"]), (shape["x"] + shape["w"], shape["y"] + shape["h"])]]
    return []


def box(ring):
    return min(p[0] for p in ring), min(p[1] for p in ring), max(p[0] for p in ring), max(p[1] for p in ring)


total = 0
for lod, rep in asset["representations"].items():
    sheets = [(f"view {name}", shapes) for name, shapes in rep["geometry"].items()] + [(d["id"], d["geometry"]) for d in rep["drawings"]]
    for name, shapes in sheets:
        drawn = [(s, rings(s)) for s in shapes if s.get("kind") != "text" and not s.get("cut")]
        walls = [(s, r) for s, r in drawn if r and s["id"].startswith("wall-") and s.get("filled") and len(r[0]) > 2]
        holes = sum(1 for s, r in walls for hole in r[1:] if max(box(hole)[2] - box(hole)[0], box(hole)[3] - box(hole)[1]) < 0.5)
        buried = 0
        for pane, r in drawn:
            wall = re.match(r"glass-tiny-window-(.+)-\d+$", pane["id"])
            if not wall or not r or min(box(r[0])[2] - box(r[0])[0], box(r[0])[3] - box(r[0])[1]) < 0.2:
                continue
            buried += sum(1 for s, _ in walls if s["id"].split("-p")[0] in ("wall-" + wall.group(1), "wall-" + wall.group(1) + "-core", "wall-" + wall.group(1) + "-cheek") and s["z"] > pane["z"])
        total += holes + buried
        if holes or buried:
            print(f"1:{lod} {name}: tiny holes {holes}, panes under their wall {buried}")
print("total", total)
