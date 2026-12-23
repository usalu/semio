"""📏️ Recomputes the measures a selection record carries from closed formulas and compares them with the fixture beside this file.

python3 -I 🐍️oracle.py          check
python3 -I 🐍️oracle.py --write  regenerate the fixture
"""
import json
import math
import pathlib
import sys

TOLERANCE = 1e-6
HALF = math.sqrt(0.5)


def line(a, b):
    return {"kind": "line", "from": a, "to": b}


def arc(center, normal, start, sweep):
    return {"kind": "arc", "center": center, "normal": normal, "from": start, "sweep": sweep}


def spline(degree, controls, weights=None):
    knots = [0.0] * (degree + 1) + [1.0] * (degree + 1)
    return {"kind": "spline", "degree": degree, "knots": knots, "controls": controls, "weights": weights or [1.0] * len(controls)}


def ring(*points):
    return {"points": [list(p) for p in points + points[:1]]}


def pieces(*items):
    return {"pieces": list(items)}


def parabola_length(base, height):
    """📈️ Arc length of the parabolic segment of chord `base` and height `height`."""
    slope = 4 * height / base
    return base / 2 * (math.sqrt(1 + slope**2) + math.asinh(slope) / slope)


def unit(v):
    size = math.hypot(*v)
    return [x / size for x in v]


def cases():
    curve = "spatial.shape.curve.polyline"
    out = []

    def case(name, geometry, kind, length=None, area=None, typology=curve, normal=None):
        out.append({"name": name, "object": {"id": "o", "typology": typology, **geometry}, "expect": {"kind": kind, "length": length, "area": area, "volume": None, "normal": None if normal is None else unit(normal)}})

    case("rectangle on the ground", ring([0, 0, 0], [4, 0, 0], [4, 3, 0], [0, 3, 0]), "wire", 14, 12, normal=[0, 0, 1])
    case("upright rectangle in XZ", ring([0, 0, 0], [4, 0, 0], [4, 0, 3], [0, 0, 3]), "wire", 14, 12, normal=[0, -1, 0])
    case("upright rectangle turned 30 degrees", ring([0, 0, 0], [4 * math.cos(math.pi / 6), 2, 0], [4 * math.cos(math.pi / 6), 2, 3], [0, 0, 3]), "wire", 14, 12, normal=[0.5, -math.cos(math.pi / 6), 0])
    case("rectangle tilted 45 degrees", ring([0, 0, 0], [4, 0, 0], [4, 3, 3], [0, 3, 3]), "wire", 8 + 6 * math.sqrt(2), 12 * math.sqrt(2), normal=[0, -1, 1])
    case("upright triangle", ring([0, 0, 0], [3, 0, 0], [3, 0, 4]), "wire", 12, 6, normal=[0, -1, 0])
    case("open polyline has no area", {"points": [[0, 0, 0], [4, 0, 0], [4, 0, 3]]}, "wire", 7)
    case("a ring that leaves its plane has no area", ring([0, 0, 0], [4, 0, 0], [4, 3, 1], [0, 3, 0]), "wire", 4 + math.sqrt(10) + math.sqrt(17) + 3)
    case("a straight curve is an edge", {"points": [[0, 0, 0], [0, 0, 5]]}, "edge", 5)
    case("upright full circle", pieces(arc([0, 0, 2], [0, -1, 0], [2, 0, 2], 2 * math.pi)), "wire", 4 * math.pi, 4 * math.pi, normal=[0, -1, 0])
    case("circle tilted 45 degrees", pieces(arc([1, 1, 1], [0, -HALF, HALF], [3, 1, 1], 2 * math.pi)), "wire", 4 * math.pi, 4 * math.pi, normal=[0, -1, 1])
    case("upright half disk: arc and diameter", pieces(arc([0, 0, 0], [0, -1, 0], [2, 0, 0], math.pi), line([-2, 0, 0], [2, 0, 0])), "wire", 2 * math.pi + 4, 2 * math.pi, normal=[0, -1, 0])
    case("open arc has a length and no area", pieces(arc([0, 0, 0], [1, 0, 0], [0, 3, 0], math.pi / 2)), "wire", 3 * math.pi / 2)
    case("upright parabolic segment: quadratic spline and chord", pieces(spline(2, [[0, 0, 0], [2, 0, 4], [4, 0, 0]]), line([4, 0, 0], [0, 0, 0])), "wire", parabola_length(4, 2) + 4, 2 / 3 * 4 * 2, normal=[0, 1, 0])
    case("tilted parabolic segment", pieces(spline(2, [[0, 0, 0], [2, 2 * math.sqrt(2), 2 * math.sqrt(2)], [4, 0, 0]]), line([4, 0, 0], [0, 0, 0])), "wire", parabola_length(4, 2) + 4, 2 / 3 * 4 * 2, normal=[0, 1, -1])
    case("upright quarter disk: rational spline and two radii", pieces(spline(2, [[3, 0, 0], [3, 0, 3], [0, 0, 3]], [1.0, HALF, 1.0]), line([0, 0, 3], [0, 0, 0]), line([0, 0, 0], [3, 0, 0])), "wire", 3 * math.pi / 2 + 6, 9 * math.pi / 4, normal=[0, -1, 0])
    case("plane object", {"origin": [0, 0, 1], "extent": [4, 3, 0.02]}, "face", None, 12, "spatial.shape.surface.plane", [0, 0, 1])
    case("another surface has no exact area", {"origin": [0, 0, 0], "extent": [4, 3, 2]}, "face", typology="spatial.shape.surface.loft")
    solids = (("a box", "spatial.shape.primitive.box", [2, 2, 3], 12), ("a cylinder takes the wider side as its diameter", "spatial.shape.solid.cylinder", [2, 1, 3], 3 * math.pi), ("a sphere takes its largest side as its diameter", "spatial.shape.solid.sphere", [2, 2, 2], 4 / 3 * math.pi), ("a primitive other than the solid cylinder is a box", "spatial.shape.primitive.cylinder", [2, 2, 3], 12))
    for name, typology, extent, volume in solids:
        out.append({"name": name, "object": {"id": "o", "typology": typology, "origin": [0, 0, 0], "extent": extent}, "expect": {"kind": "solid", "length": None, "area": None, "volume": volume, "normal": None}})
    return out


def rendered():
    dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(", ", ": "))
    head = {"schema": "cad.interaction-spec.selection-measures", "note": "Measures of one selected object as the app records them: length of a curve, area of a closed flat curve in its own plane or of a plane object, volume of a solid, unit normal of a closed flat curve (right hand along the walking direction) or a plane object. null means the member is absent.", "tolerance": TOLERANCE}
    return "{\n" + "".join(f"  {dump(k)}: {dump(v)},\n" for k, v in head.items()) + '  "cases": [\n' + ",\n".join("    " + dump(case) for case in cases()) + "\n  ]\n}\n"


if __name__ == "__main__":
    fixture = pathlib.Path(__file__).with_name("🔣️.json")
    if sys.argv[1:] == ["--write"]:
        fixture.write_text(rendered(), encoding="utf8")
    elif fixture.read_text(encoding="utf8") != rendered():
        sys.exit("the fixture differs from the recomputed one")
    print(f"{len(cases())} cases")
