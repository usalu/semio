"""🧭️ Builds the world outline from the hand-drawn rings in `world/*.txt`, the lakes in `lakes.txt` and the relief control points in `relief.txt`, and proves it with shapely.

`.venv/bin/python build.py` writes the draft `🗑️generated/cartographer/world.json`; `--write` also writes `🗂️catalog/🗺️world/🔣️.json` when no check fails.
A ring starts with `= name` and runs over the following lines and files until the next `=`; `#` starts a comment.
The elevation of a land cell of 2.5° is the inverse-distance mean of the three nearest control points, measured on the sphere.
"""
import json, math, pathlib, sys
from shapely import STRtree
from shapely.geometry import Polygon, Point, box
from shapely.ops import unary_union
from shapely.prepared import prep
from shapely.validation import explain_validity

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[8]
STAFFAGE = ROOT / "🎓️teaching/🏛️architecture/🧍️staffage"
OUT = STAFFAGE / "🗂️catalog/🗺️world/🔣️.json"
POINTS = STAFFAGE / "🧫️fixtures/🗺️world/🔣️.json"
DRAFT = HERE.parents[1] / "🗑️generated/cartographer/world.json"
CELL = 2.5

def rings(paths):
    out = []
    for path in paths:
        for line in path.read_text().splitlines():
            line = line.split("#")[0].strip()
            if line.startswith("="):
                out.append((line[1:].strip(), []))
            elif line:
                out[-1][1].extend([round(float(a), 2), round(float(b), 2)] for a, b in (p.split(",") for p in line.split()))
    return out

land = rings(sorted((HERE / "world").glob("*.txt")))
lakes = rings([HERE / "lakes.txt"])
problems = []
names = [n for n, _ in land + lakes]
problems += [f"duplicate name {n}" for n in set(names) if names.count(n) > 1]
for n, r in land + lakes:
    if len(r) < 3 or not Polygon(r).is_valid:
        problems.append(f"invalid ring {n}: {explain_validity(Polygon(r)) if len(r) > 2 else 'short'}")
    problems += [f"repeated point in {n}: {a}" for a, b in zip(r, r[1:] + r[:1]) if a == b]
    problems += [f"outside the sheet in {n}: {p}" for p in r if not (-180 <= p[0] <= 180 and -90 <= p[1] <= 90)]
shapes = [Polygon(r).buffer(0) for _, r in land]
holes = [Polygon(r).buffer(0) for _, r in lakes]
for group, label in ((shapes, land), (holes, lakes)):
    tree = STRtree(group)
    for i, j in zip(*tree.query(group, predicate="intersects")):
        if i < j:
            problems.append(f"rings meet: {label[i][0]} and {label[j][0]} near {group[i].intersection(group[j]).representative_point().wkt}")
full = unary_union(shapes)
for (n, _), hole in zip(lakes, holes):
    if not full.contains(hole):
        problems.append(f"lake {n} leaves the land near {hole.difference(full).representative_point().wkt}")
ground = full.difference(unary_union(holes))
prepared = prep(ground)
stations = json.loads((STAFFAGE / "🗂️catalog/🌍️climate/🔣️.json").read_text())["stations"]
dry = [(s["id"], s["at"], round(ground.distance(Point(s["at"])), 3)) for s in stations if not prepared.contains(Point(s["at"]))]
problems += [f"station in water: {d}" for d in dry]
known = json.loads(POINTS.read_text())["points"] if POINTS.exists() else []
wrong = [(p["id"], p["at"], p["land"], round((ground.boundary if p["land"] else ground).distance(Point(p["at"])) if prepared.contains(Point(p["at"])) != p["land"] else 0, 3)) for p in known if prepared.contains(Point(p["at"])) != p["land"]]
problems += [f"known point wrong: {w}" for w in wrong]

def vector(lon, lat):
    l, p = math.radians(lon), math.radians(lat)
    return (math.cos(p) * math.cos(l), math.cos(p) * math.sin(l), math.sin(p))

controls = [(vector(float(a), float(b)), float(c)) for line in (HERE / "relief.txt").read_text().splitlines() if not line.startswith("#") for a, b, c in (p.split(",") for p in line.split())]

def elevation(lon, lat):
    v = vector(lon, lat)
    near = sorted((sum((a - b) ** 2 for a, b in zip(v, w)), h) for w, h in controls)[:3]
    weights = [1 / (d + 1e-5) ** 1.5 for d, _ in near]
    return int(round(sum(w * h for w, (_, h) in zip(weights, near)) / sum(weights) / 10) * 10)

rows = []
for i in range(int(180 / CELL)):
    top, row = 90 - i * CELL, []
    for j in range(int(360 / CELL)):
        left = -180 + j * CELL
        cell = box(left, top - CELL, left + CELL, top)
        is_land = prepared.intersects(cell) and ground.intersection(cell).area >= 0.04 * CELL * CELL or any(cell.covers(Point(s["at"])) for s in stations)
        row.append(elevation(left + CELL / 2, top - CELL / 2) if is_land else None)
    rows.append(row)

previous = json.loads(OUT.read_text())
old = previous["elevation"]["rows"]
appeared = [(-180 + (j + .5) * CELL, 90 - (i + .5) * CELL, v) for i, r in enumerate(rows) for j, v in enumerate(r) if v is not None and old[i][j] is None]
vanished = [(-180 + (j + .5) * CELL, 90 - (i + .5) * CELL, old[i][j]) for i, r in enumerate(rows) for j, v in enumerate(r) if v is None and old[i][j] is not None]
changed = [(-180 + (j + .5) * CELL, 90 - (i + .5) * CELL, old[i][j], v) for i, r in enumerate(rows) for j, v in enumerate(r) if v is not None and old[i][j] is not None and v != old[i][j]]

reference = {"id": "authored-world", "citation": "Land and lake outlines drawn by hand from recalled coordinates of capes, bays, straits and coastal towns, and mean ground elevation from hand-set control points; generalised for a map 390 to 1600 px wide that zooms to a continent, not survey data."}
dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":"))
block = lambda items: "[\n" + ",\n".join(dump(v) for v in items) + "\n]"
text = f'{{"$schema":"../../🧬️schema/🌍️climate/🔣️.json","version":"semio.staffage-climate/v1","land":{block([r for _, r in land])},\n"lakes":{block([r for _, r in lakes])},\n"elevation":{{"cellDeg":{CELL},"rows":{block(rows)}}},\n"references":{block([reference])}}}\n'
DRAFT.parent.mkdir(parents=True, exist_ok=True)
DRAFT.write_text(text)
(DRAFT.parent / "names.json").write_text(dump({"land": [n for n, _ in land], "lakes": [n for n, _ in lakes]}))

count = sum(len(r) for _, r in land + lakes)
print("land rings", len(land), "lakes", len(lakes), "points", count, "land", sum(len(r) for _, r in land), "lake", sum(len(r) for _, r in lakes), "land cells", sum(v is not None for r in rows for v in r))
print("stations on land", len(stations) - len(dry), "of", len(stations))
print("known points right", len(known) - len(wrong), "of", len(known), "land", sum(p["land"] for p in known), "sea", sum(not p["land"] for p in known))
print("cells appeared", len(appeared), appeared if "--cells" in sys.argv else "", "vanished", len(vanished), vanished if "--cells" in sys.argv else "", "changed", len(changed), changed[:20] if "--cells" in sys.argv else "")
print("problems", len(problems))
for p in problems:
    print(" ", p)
if "--sizes" in sys.argv:
    print(" ".join(f"{n}:{len(r)}" for n, r in land + lakes))
if "--write" in sys.argv and not problems:
    OUT.write_text(text)
    print("written", OUT)
