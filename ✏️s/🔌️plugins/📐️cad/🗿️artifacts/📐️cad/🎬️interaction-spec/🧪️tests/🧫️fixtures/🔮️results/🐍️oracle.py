"""🔮️ Oracle of the live results: what every computed commit (booleans, split, trim, fillet, chamfer) has to build.

Every measure is a closed form over boxes, upright cylinders, polylines and axis planes; blended solids come from the
kernel oracle of the edge blends. `parts` counts the created solids and curves, `bounds` is their world box. OpenCASCADE
reproduces volume and solid count of every solid row through `🔮️opencascade.mjs` beside this file.

`python3 -I 🐍️oracle.py` (or `check`) checks the table, `--write` rewrites it.
"""
import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve()
KERNEL = HERE.parents[9] / "🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🐍️oracle.py"
spec = importlib.util.spec_from_file_location("solid_edges", KERNEL)
kernel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kernel)


def box(origin, extent):
    return {"kind": "box", "origin": origin, "extent": extent}


def cylinder(origin, extent):
    return {"kind": "cylinder", "origin": origin, "extent": extent}


def wire(*points):
    return {"kind": "wire", "points": [list(point) for point in points]}


SCENE = {
    "a": box([0, 0, 0], [2, 2, 2]), "b": box([1, 1, 1], [2, 2, 2]), "touch": box([2, 0, 0], [2, 2, 2]), "far": box([6, 0, 0], [1, 1, 1]),
    "swallow": box([-1, -1, -1], [4, 4, 4]), "plate": box([0, 0, 0], [4, 4, 1]), "drill": cylinder([1, 1, -1], [2, 2, 3]), "corner": cylinder([-1, -1, 0], [2, 2, 2]),
    "bar": box([0, 0, 0], [5, 1, 1]), "knife": box([2, -1, -1], [1, 3, 3]), "block": box([0, 0, 0], [4, 3, 2]),
    "wa": wire((0, 0, 0), (3, 0, 0)), "wb": wire((4, 1, 0), (4, 5, 0)), "run": wire((0, 0, 0), (4, 0, 0)), "bent": wire((0, 0, 0), (4, 0, 0), (4, 3, 0)),
    "atx1": wire((1, -1, 0), (1, 1, 0)), "aty2": wire((3, 2, 0), (5, 2, 0)), "boxcut": wire((1, -1, 0), (1, 3, 0)),
    "low": {"kind": "plane", "point": [0, 0, 1], "normal": [0, 0, 1]}, "high": {"kind": "plane", "point": [0, 0, 5], "normal": [0, 0, 1]},
}


def corners(name):
    """📦️ The lower and upper corner of a box or cylinder of the scene."""
    origin, extent = SCENE[name]["origin"], SCENE[name]["extent"]
    return [origin, [o + e for o, e in zip(origin, extent)]]


def volume(solid):
    return math.prod(max(0, high - low) for low, high in zip(*solid))


def common(a, b):
    return [[max(a[0][i], b[0][i]) for i in range(3)], [min(a[1][i], b[1][i]) for i in range(3)]]


def hull(*solids):
    return [[min(s[0][i] for s in solids) for i in range(3)], [max(s[1][i] for s in solids) for i in range(3)]]


def cylinder_volume(name):
    width, _, height = SCENE[name]["extent"]
    return math.pi * (width / 2) ** 2 * height


def axis_plane(name):
    """✂️ The axis and offset of a cutter: a level plane, or the upright plane through a wire along x or y."""
    cutter = SCENE[name]
    if cutter["kind"] == "plane":
        return 2, cutter["point"][2]
    start, end = cutter["points"]
    axis = 0 if start[0] == end[0] else 1
    return axis, start[axis]


def halves(solid, plane):
    axis, offset = plane
    if not solid[0][axis] < offset < solid[1][axis]:
        return [solid]
    low, high = [list(solid[0]), list(solid[1])], [list(solid[0]), list(solid[1])]
    low[1][axis], high[0][axis] = offset, offset
    return [low, high]


def cut_box(name, cutters):
    pieces = [corners(name)]
    for cutter in cutters:
        pieces = [half for piece in pieces for half in halves(piece, axis_plane(cutter))]
    return pieces


def kept_box(name, cutters):
    """🪚️ What a trim keeps of a box: at every plane, the side that does not hold the box's origin."""
    piece, origin = corners(name), SCENE[name]["origin"]
    for cutter in cutters:
        axis, offset = axis_plane(cutter)
        side = (origin[axis] > offset) - (origin[axis] < offset)
        piece = next(half for half in halves(piece, (axis, offset)) if side * ((half[0][axis] + half[1][axis]) / 2 - offset) < 0)
    return piece


def cut_wire(name, cutters):
    """〰️ The pieces of a polyline cut where it crosses the planes, in the order of the curve."""
    planes = [axis_plane(cutter) for cutter in cutters]
    pieces = [[SCENE[name]["points"][0]]]
    for start, end in zip(SCENE[name]["points"], SCENE[name]["points"][1:]):
        crossings = sorted((offset - start[axis]) / (end[axis] - start[axis]) for axis, offset in planes if (start[axis] - offset) * (end[axis] - offset) < 0)
        for share in crossings:
            at = [s + (e - s) * share for s, e in zip(start, end)]
            pieces[-1].append(at)
            pieces.append([at])
        pieces[-1].append(end)
    return pieces


def length(piece):
    return sum(math.dist(a, b) for a, b in zip(piece, piece[1:]))


def around(points):
    return [[min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]]


def row(name, action, params, expect):
    return {"name": name, "action": action, "params": params, "expect": expect}


def refused(name, action, params, code):
    return row(name, action, params, {"refused": code})


def united(name, targets, overlap, parts):
    total = sum(volume(corners(t)) for t in targets)
    measures = {"volume": total - overlap, "overlapVolume": overlap, "parts": parts, "bounds": hull(*map(corners, targets))}
    return row(name, "solid.union", {"targets": targets}, measures)


def boolean_rows():
    meet = lambda a, b: volume(common(corners(a), corners(b)))
    assert meet("a", "far") == meet("a", "touch") == meet("a", "b") * meet("touch", "far") == 0
    notch, shaft = meet("a", "b"), cylinder_volume("corner") / 4
    hole = cylinder_volume("drill") * SCENE["plate"]["extent"][2] / SCENE["drill"]["extent"][2]
    quarter = cylinder_volume("corner") / 4 * SCENE["plate"]["extent"][2] / SCENE["corner"]["extent"][2]
    difference = lambda name, base, cutters, removed, parts, bounds: row(name, "solid.difference", {"base": base, "cutters": cutters}, {"volume": volume(corners(base[0])) - removed, "removedVolume": removed, "parts": parts, "bounds": bounds})
    return [
        united("union: two overlapping boxes", ["a", "b"], meet("a", "b"), 1),
        united("union: boxes sharing a face", ["a", "touch"], 0, 1),
        united("union: disjoint boxes", ["a", "far"], 0, 2),
        united("union: three boxes", ["a", "b", "touch"], meet("a", "b") + meet("b", "touch"), 1),
        refused("union: one operand", "solid.union", {"targets": ["a"]}, "union-needs-two"),
        row("intersection: overlapping boxes", "solid.intersection", {"first": ["a"], "second": ["b"]}, {"volume": notch, "parts": 1, "bounds": common(corners("a"), corners("b"))}),
        refused("intersection: disjoint", "solid.intersection", {"first": ["a"], "second": ["far"]}, "empty-shape"),
        row("intersection: box and a cylinder on its edge", "solid.intersection", {"first": ["a"], "second": ["corner"]}, {"volume": shaft, "parts": 1, "bounds": common(corners("a"), corners("corner"))}),
        difference("difference: corner notch", ["a"], ["b"], notch, 1, corners("a")),
        difference("difference: through hole", ["plate"], ["drill"], hole, 1, corners("plate")),
        refused("difference: cutter swallows the base", "solid.difference", {"base": ["a"], "cutters": ["swallow"]}, "empty-shape"),
        difference("difference: the cut leaves two solids", ["bar"], ["knife"], meet("bar", "knife"), 2, corners("bar")),
        difference("difference: two cutters", ["plate"], ["drill", "corner"], hole + quarter, 1, corners("plate")),
    ]


def split_row(name, targets, cutters):
    boxes = [piece for t in targets if SCENE[t]["kind"] == "box" for piece in cut_box(t, cutters)]
    curves = [piece for t in targets if SCENE[t]["kind"] == "wire" for piece in cut_wire(t, cutters)]
    measures = {}
    if boxes:
        measures["volume"] = sum(map(volume, boxes))
    if curves:
        measures["length"] = sum(map(length, curves))
    measures["parts"] = len(boxes) + len(curves)
    measures["bounds"] = hull(*boxes, *(around(piece) for piece in curves))
    return row(name, "edit.split", {"targets": targets, "cutters": cutters}, measures)


def trim_row(name, targets, cutters):
    solids = [t for t in targets if SCENE[t]["kind"] == "box"]
    boxes = [kept_box(t, cutters) for t in solids]
    cuts = [cut_wire(t, cutters) for t in targets if SCENE[t]["kind"] == "wire"]
    curves = [piece for cut in cuts for piece in cut[1:]]
    measures = {}
    if boxes:
        measures["volume"] = sum(map(volume, boxes))
        measures["removedVolume"] = sum(volume(corners(t)) for t in solids) - measures["volume"]
    if curves:
        measures["length"] = sum(map(length, curves))
        measures["removedLength"] = sum(length(cut[0]) for cut in cuts)
    measures["parts"] = len(boxes) + len(curves)
    measures["bounds"] = hull(*boxes, *(around(piece) for piece in curves))
    return row(name, "edit.trim", {"targets": targets, "cutters": cutters}, measures)


def cut_rows():
    assert all(len(cut_wire(t, cutters)) == 1 for t, cutters in (("run", ["low"]),)) and cut_box("a", ["high"]) == [corners("a")]
    return [
        split_row("split: polyline by two lines", ["bent"], ["atx1", "aty2"]),
        split_row("split: box at its middle", ["a"], ["low"]),
        split_row("split: box by a curve", ["a"], ["boxcut"]),
        split_row("split: box by two planes", ["a"], ["low", "boxcut"]),
        split_row("split: a box and a polyline at once", ["a", "bent"], ["atx1"]),
        trim_row("trim: line by a line", ["run"], ["atx1"]),
        trim_row("trim: box by a plane", ["a"], ["low"]),
        trim_row("trim: box by two planes", ["a"], ["low", "boxcut"]),
        trim_row("trim: a box and a polyline at once", ["a", "bent"], ["atx1"]),
        refused("trim: cutter misses", "edit.trim", {"targets": ["a"], "cutters": ["high"]}, "cutters-miss"),
    ]


def picks(*points):
    return [{"object": "block", "at": list(point)} for point in points]


def solid_blend(name, shape, points, size):
    """🎨️ A blend of block edges: the kernel oracle's volume of the rebuilt solid, or its refusal."""
    action, parameter = f"edit.{shape}", "radius" if shape == "fillet" else "distance"
    params = {"edges": picks(*points), parameter: size}
    found = kernel.expected({"name": name, "solid": kernel.BLOCK, "blend": shape, "edges": points, "size": size})
    if "refused" in found:
        return refused(name, action, params, found["refused"])
    whole = volume(corners("block"))
    return row(name, action, params, {"volume": found["volume"], "volumeChange": found["volume"] - whole, "parts": 1, "bounds": corners("block")})


def corner_blend(name, shape, size):
    """📐️ The corner of the wires `wa` and `wb`: setback t = size / tan(a/2) for an arc, `size` for a bevel."""
    action, parameter = f"edit.{shape}", "radius" if shape == "fillet" else "distance"
    (start, near), (from_corner, far) = SCENE["wa"]["points"], SCENE["wb"]["points"]
    corner = [from_corner[0], near[1], 0]
    first, second, angle = math.dist(start, corner), math.dist(far, corner), math.pi / 2
    setback = size / math.tan(angle / 2) if shape == "fillet" else size
    params = {"edges": ["wa", "wb"], parameter: size}
    if setback >= min(first, second):
        return refused(name, action, params, "corner-too-large")
    joint = size * (math.pi - angle) if shape == "fillet" else 2 * setback * math.sin(angle / 2)
    return row(name, action, params, {"length": first - setback + joint + second - setback, "parts": 1})


def blend_rows():
    top = kernel.TOP
    rows = [
        solid_blend("fillet: one edge of a box", "fillet", top[:1], 0.5),
        solid_blend("fillet: all top edges of a box", "fillet", top, 0.5),
        solid_blend("chamfer: one edge of a box", "chamfer", top[:1], 0.5),
        solid_blend("chamfer: all top edges of a box", "chamfer", top, 0.5),
        solid_blend("fillet: radius too large for a box", "fillet", top, 5),
        corner_blend("fillet: corner of two curves", "fillet", 2),
        corner_blend("chamfer: corner of two curves", "chamfer", 2),
        corner_blend("fillet: radius too large for a corner", "fillet", 5),
    ]
    edge = SCENE["block"]["extent"][0]
    for found, section in ((rows[0], 0.5 ** 2 * (1 - math.pi / 4)), (rows[2], 0.5 ** 2 / 2)):
        assert abs(found["expect"]["volumeChange"] + section * edge) < 1e-6, found["name"]
    return rows


def rendered():
    table = {"schema": "cad.interaction-spec.results", "note": "Written by 🐍️oracle.py. A cylinder is upright in the box `origin`/`extent`; a plane is level; a wire used as a cutter stands for the upright plane through it. `edges` picks a solid edge by a point on it. A trim keeps the side of each plane that does not hold the solid's origin, and of a curve all but its first piece.", "scene": SCENE}
    dump = lambda value: json.dumps(value, ensure_ascii=False)
    head = "".join(f"  {dump(key)}: {dump(value)},\n" for key, value in table.items())
    return "{\n" + head + '  "cases": [\n' + ",\n".join("    " + dump(case) for case in [*boolean_rows(), *cut_rows(), *blend_rows()]) + "\n  ]\n}\n"


def near(a, b):
    number = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
    if number(a) and number(b):
        return abs(a - b) <= 1e-9 * max(1, abs(a))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(near(a[key], b[key]) for key in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(near, a, b))
    return a == b


def main(argv):
    if argv not in ([], ["check"], ["--check"], ["--write"]):
        print("usage: oracle.py [check | --write]")
        return 2
    path, text = HERE.with_name("🔣️.json"), rendered()
    if argv == ["--write"]:
        path.write_text(text, encoding="utf8")
    if not near(json.loads(path.read_text(encoding="utf8")), json.loads(text)):
        print("the table differs from the oracle: run --write")
        return 1
    print(f"{len(json.loads(text)['cases'])} results agree")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
