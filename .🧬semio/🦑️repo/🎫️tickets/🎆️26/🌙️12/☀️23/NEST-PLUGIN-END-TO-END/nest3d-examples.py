"""Writes the nest3d example assets and outcome fixtures in the canonical text of the schema crate."""
import json
import math
import pathlib

repo = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "AGENTS.md").is_file())
examples = repo / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples"


def f(*values):
    return [float(v) for v in values]


def box(width, depth, height):
    return {"kind": "box", "width": float(width), "depth": float(depth), "height": float(height)}


def prism(outline, cap, height):
    n = len(outline)
    positions = [float(v) for z in (0, height) for x, y in outline for v in (x, y, z)]
    indices = [v for a, b, c in cap for v in (a, c, b)] + [v + n for t in cap for v in t]
    for i in range(n):
        j = (i + 1) % n
        indices += [i, j, n + j, i, n + j, n + i]
    return {"kind": "mesh", "positions": positions, "indices": indices}


def pyramid(side, height):
    positions = f(0, 0, 0, side, 0, 0, side, side, 0, 0, side, 0, side / 2, side / 2, height)
    return {"kind": "mesh", "positions": positions, "indices": [0, 2, 1, 0, 3, 2, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4]}


def part(identity, label, shape, quantity, mass, **extra):
    row = {"id": identity, "label": label, "shape": shape, "quantity": quantity, "priority": extra.get("priority", 0), "value": float(extra.get("value", 0)), "mass": float(mass), "orientation": extra.get("orientation", "Upright"), "stackable": extra.get("stackable", True)}
    if "maxLoad" in extra:
        row["maxLoad"] = float(extra["maxLoad"])
    row["fragile"] = extra.get("fragile", False)
    for key in ("group", "unloadOrder", "material", "color"):
        if key in extra:
            row[key] = extra[key]
    return row


def color(r, g, b):
    return {"r": r, "g": g, "b": b, "a": 255}


def container(identity, label, shape, **extra):
    row = {"id": identity, "label": label, "shape": shape, "obstacles": [], "quantity": 1, "cost": float(extra.get("cost", 0))}
    if "maxMass" in extra:
        row["maxMass"] = float(extra["maxMass"])
    row["wallClearance"] = float(extra.get("wallClearance", 0))
    row["loadingSide"] = extra.get("loadingSide", "Top")
    return row


def rules(seed, **extra):
    row = {"clearance": float(extra.get("clearance", 0)), "objective": extra.get("objective", "MinimiseExtent"), "minSupportRatio": float(extra.get("support", 0.8)), "gravity": extra.get("gravity", True)}
    if "balance" in extra:
        row["balance"] = {"maxOffsetX": float(extra["balance"][0]), "maxOffsetY": float(extra["balance"][1])}
    row.update({"lifoUnload": extra.get("lifo", False), "noInterlocking": extra.get("noInterlocking", False), "cavityNesting": extra.get("cavity", False), "seed": seed})
    return row


def placement(identity, copy, container_id, x, y, z, pinned=False):
    return {"partId": identity, "copy": copy, "containerId": container_id, "containerCopy": 0, "pose": {"x": float(x), "y": float(y), "z": float(z), "qx": 0.0, "qy": 0.0, "qz": 0.0, "qw": 1.0}, "pinned": pinned}


pallet = {
    "parts": [
        part("carton-fragile", "Glassware carton", box(400, 400, 200), 2, 3, stackable=False, fragile=True, color=color(214, 92, 76)),
        part("carton-large", "Large carton", box(600, 400, 300), 4, 12, maxLoad=60, color=color(166, 124, 82)),
        part("carton-medium", "Medium carton", box(400, 300, 250), 8, 6, maxLoad=30, color=color(196, 160, 110)),
        part("carton-small", "Small carton", box(300, 200, 150), 12, 2.5, maxLoad=12, color=color(222, 196, 150)),
    ],
    "containers": [container("euro-pallet", "Euro pallet 1200 x 800", box(1200, 800, 1500), maxMass=1000)],
    "rules": rules(7, balance=(100, 75)),
    "placements": [placement("carton-large", i, "euro-pallet", 600 * (i % 2), 400 * (i // 2), 0, True) for i in range(4)],
}

trailer = {
    "parts": [
        part("stop-1-parcel", "Parcels for the first stop", box(600, 500, 400), 8, 18, maxLoad=40, group="stop-1", unloadOrder=1, color=color(76, 140, 196)),
        part("stop-2-pallet", "Pallets for the second stop", box(1200, 1000, 1100), 4, 420, maxLoad=600, group="stop-2", unloadOrder=2, color=color(110, 170, 96)),
        part("stop-3-crate", "Crates for the third stop", box(1200, 800, 1000), 4, 550, maxLoad=800, group="stop-3", unloadOrder=3, color=color(180, 132, 84)),
    ],
    "containers": [container("container-20ft", "20 ft container", box(5898, 2352, 2393), cost=950, maxMass=21700, loadingSide="PlusX")],
    "rules": rules(11, objective="MinimiseCount", support=0.75, lifo=True),
    "placements": [placement("stop-1-parcel", i, "container-20ft", 2400, 500 * (i % 4), 400 * (i // 4)) for i in range(8)]
    + [placement("stop-2-pallet", i, "container-20ft", 1200, 1000 * (i % 2), 1100 * (i // 2)) for i in range(4)]
    + [placement("stop-3-crate", i, "container-20ft", 0, 800 * (i % 2), 1000 * (i // 2)) for i in range(4)],
}

build = {
    "parts": [
        part("bracket", "Angle bracket", prism([(0, 0), (40, 0), (40, 10), (10, 10), (10, 30), (0, 30)], [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5)], 12), 6, 0.011, orientation="Free", material="PA12", color=color(120, 130, 150)),
        part("hex-spacer", "Hexagonal spacer", prism([(5, 0), (15, 0), (20, 9), (15, 18), (5, 18), (0, 9)], [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5)], 8), 10, 0.0022, orientation="Quarter", material="PA12", color=color(230, 170, 60)),
        part("pyramid", "Pyramid", pyramid(20, 25), 4, 0.0034, orientation={"List": {"quaternions": [[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0]]}}, material="PA12", color=color(90, 170, 150)),
        part("star", "Four-point star", prism([(15, 0), (20, 10), (30, 15), (20, 20), (15, 30), (10, 20), (0, 15), (10, 10)], [(7, 0, 1), (1, 2, 3), (3, 4, 5), (5, 6, 7), (7, 1, 3), (7, 3, 5)], 6), 5, 0.0018, orientation="Free", material="PA12", color=color(200, 90, 150)),
        part("wedge", "Wedge", prism([(0, 0), (30, 0), (0, 20)], [(0, 1, 2)], 15), 8, 0.0046, orientation="Free", material="PA12", color=color(100, 160, 90)),
    ],
    "containers": [container("build-volume", "Build volume 220 x 220 x 250", box(220, 220, 250), wallClearance=5)],
    "rules": rules(23, clearance=2, support=0, gravity=False, noInterlocking=True, cavity=True),
    "placements": [placement(identity, 0, "build-volume", x, 5, 5) for identity, x in (("bracket", 5), ("hex-spacer", 55), ("pyramid", 85), ("star", 115), ("wedge", 155))],
}

ROSTER = [("📦️mixed-carton-pallet", "mixed-carton-pallet", pallet), ("🚛️loaded-container", "loaded-container-unload-order", trailer), ("🖨️additive-build-volume", "additive-build-volume", build)]


def text(value):
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False)


def dsl(document):
    lines = ["semio nest.nest3d.dsl v1", "rules " + text(document["rules"])]
    for keyword, key in (("part", "parts"), ("container", "containers"), ("placement", "placements")):
        lines += [f"{keyword} {text(row)}" for row in document[key]]
    return "\n".join(lines) + "\n"


def volume(shape):
    if shape["kind"] == "box":
        return shape["width"] * shape["depth"] * shape["height"]
    p, total = shape["positions"], 0.0
    for t in zip(*[iter(shape["indices"])] * 3):
        a, b, c = (p[3 * i:3 * i + 3] for i in t)
        total += a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])
    return total / 6


def height(shape):
    return shape["height"] if shape["kind"] == "box" else max(shape["positions"][2::3])


def outcome(identity, document):
    parts = {row["id"]: row for row in document["parts"]}
    placed = document["placements"]
    used = {row["containerId"] for row in placed}
    placed_volume = sum(volume(parts[row["partId"]]["shape"]) for row in placed)
    return {
        "schema": "s.nest.nest3d.example-outcome/v1",
        "example": identity,
        "seed": document["rules"]["seed"],
        "parts": [row["id"] for row in document["parts"]],
        "containers": [row["id"] for row in document["containers"]],
        "copies": sum(row["quantity"] for row in document["parts"]),
        "placed": len(placed),
        "pinned": sum(row["pinned"] for row in placed),
        "placedMass": round(math.fsum(parts[row["partId"]]["mass"] for row in placed), 6),
        "placedVolume": round(placed_volume, 6),
        "fillRatio": round(placed_volume / sum(volume(row["shape"]) for row in document["containers"] if row["id"] in used), 9),
        "usedHeight": max(row["pose"]["z"] + height(parts[row["partId"]]["shape"]) for row in placed),
    }


if __name__ == "__main__":
    for folder, identity, document in ROSTER:
        slug = folder
        assets = examples / folder / "🖼️assets" / slug
        fixtures = examples / folder / "🧪️tests" / "🧫️fixtures" / "🧩️example"
        assets.mkdir(parents=True, exist_ok=True)
        fixtures.mkdir(parents=True, exist_ok=True)
        (assets / "🗣️.dsl.semio").write_text(dsl(document), "utf-8")
        (fixtures / "🔣️.json").write_text(json.dumps(outcome(identity, document), indent=2, ensure_ascii=False) + "\n", "utf-8")
        print(identity, outcome(identity, document), len(dsl(document)))
