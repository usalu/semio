"""Writes the tag-untagged fixture: the expected anchors, computed from the committed house snapshot without the Rust code. Run: python3 -I tag-anchors-1223.py <subset root>"""
import json, math, sys

root = sys.argv[1]
model = "🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json"
data = json.load(open(f"{root}/{model}"))


def xy(point):
    return [point["x"], point["y"]]


def walk(axis, distance=None):
    """The point `distance` metres along a line or bulged arc; its middle without one."""
    kind, seg = next(iter(axis.items()))
    a, b = xy(seg["start"]), xy(seg["end"])
    dx, dy = b[0] - a[0], b[1] - a[1]
    chord = math.hypot(dx, dy)
    bulge = seg.get("bulge", 0.0)
    if kind == "Line" or abs(bulge) < 1e-12:
        t = 0.5 if distance is None else distance / chord
        return [a[0] + t * dx, a[1] + t * dy]
    sweep = 4 * math.atan(bulge)
    radius = chord / (2 * math.sin(abs(sweep) / 2))
    away = math.copysign(radius * math.cos(sweep / 2), bulge)
    centre = [(a[0] + b[0]) / 2 - dy / chord * away, (a[1] + b[1]) / 2 + dx / chord * away]
    length = radius * abs(sweep)
    t = 0.5 if distance is None else distance / length
    angle = math.atan2(a[1] - centre[1], a[0] - centre[0]) + sweep * t
    return [centre[0] + radius * math.cos(angle), centre[1] + radius * math.sin(angle)]


def mean(points):
    return points and [sum(p[0] for p in points) / len(points), sum(p[1] for p in points) / len(points)]


def hosts(row):
    return data["walls"].get(row["host"]) or data.get("curtain_walls", {})[row["host"]]


def space_point(row):
    kind, body = next(iter(row["boundary"].items()))
    return xy(body["seed"]) if kind == "Bounded" else mean([xy(v["point"]) for v in body["outline"]])


def records(category, storey):
    table = lambda name: data.get(name, {}).items()
    own = lambda name: sorted((i, r) for i, r in table(name) if r["storey"] == storey)
    kinds = {"doors": "Door", "windows": "Window", "openings": "Void"}
    if category in kinds:
        found = sorted((i, r) for i, r in table("openings") if kinds[category] in r["kind"] and hosts(r)["storey"] == storey)
        return [(i, walk(hosts(r)["axis"], r["offset"])) for i, r in found]
    if category in ("walls", "curtain-walls", "beams"):
        return [(i, walk(r["axis"])) for i, r in own(category.replace("-", "_"))]
    if category == "columns":
        return [(i, xy(r["position"])) for i, r in own("columns")]
    if category == "slabs":
        return [(i, mean([xy(v["point"]) for v in r["boundary"]])) for i, r in own("slabs")]
    if category == "roofs":
        return [(i, mean([xy(v["point"]) for v in r["footprint"]])) for i, r in own("roofs")]
    if category == "stairs":
        return [(i, xy(r["start"])) for i, r in own("stairs")]
    if category == "railings":
        return [(i, mean([xy(p) for p in r["path"]])) for i, r in own("railings")]
    if category == "spaces":
        return [(i, space_point(r)) for i, r in own("spaces")]
    building = data["storeys"][storey]["building"]
    found = sorted((i, r) for i, r in table("grids") if r["building"] == building)
    return [(i, mean([xy(r["start"]), xy(r["end"])])) for i, r in found]


ORDER = ["doors", "windows", "openings", "walls", "curtain-walls", "columns", "beams", "slabs", "roofs", "stairs", "railings", "spaces", "grids"]
READS = {"spaces": "Number", "doors": "Type", "windows": "Type", "openings": "Type"}


def case(storey, categories):
    tagged = {t["element"] for t in data["tags"].values() if t["on"] == {"Storey": {"storey": storey}}}
    chosen = [c for c in ORDER if not categories or c in categories]
    expected = [{"element": i, "category": READS.get(c, "Name"), "at": [round(v, 9) + 0.0 for v in at]} for c in chosen for i, at in records(c, storey) if i not in tagged and at]
    return {"storey": storey, "categories": categories, "expected": expected}


cases = [case(storey, []) for storey in sorted(data["storeys"])] + [case("st-ground", ["doors", "spaces"]), case("st-basement", ["walls"])]
target = f"{root}/🧪️tests/🧫️fixtures/🔖️tag-untagged"
import os

os.makedirs(target, exist_ok=True)
with open(f"{target}/🔣️.json", "w") as out:
    json.dump({"description": "Expected tags of `tag-untagged` over the house snapshot: per storey and category choice, the element, what its tag reads and the plan point it stands at. Written independently of the Rust code.", "model": "../🌿️gbxml/🏠️house/📸️snapshot/🔣️.json", "cases": cases}, out, indent=2, ensure_ascii=False)
    out.write("\n")
for c in cases:
    print(c["storey"], c["categories"] or "all", len(c["expected"]))
