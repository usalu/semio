"""🖇️ Oracle of the edge blends a session offers on picked edges: what `scene.edgeBlend` assigns and `blend-outline` draws, standard library only.

The solid mathematics is the kernel oracle of the blends; this file frames the scene objects as solids, resolves every
pick by a point on it and derives the grip and the drawn lines. `at` is the middle of a picked edge or a point inside a
picked face, so no runtime depends on another one's edge numbers.

`python3 -I 🐍️oracle.py` checks the table, `--write` rewrites it.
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
add, sub, mul, dot, norm, unit = kernel.add, kernel.sub, kernel.mul, kernel.dot, kernel.norm, kernel.unit

BOX, CURVE, SOLID = "spatial.shape.primitive.box", "spatial.shape.curve.line", "spatial.shape.solid.derived"


def box(name, origin, extent, yaw=0.0):
    return {"id": name, "typology": BOX, "origin": origin, "extent": extent, "yaw": yaw}


def turned(yaw, origin, point):
    c, s = math.cos(yaw), math.sin(yaw)
    return add(origin, [point[0] * c - point[1] * s, point[0] * s + point[1] * c, point[2]])


def model_of(obj):
    """🏛️ The planar solid of a scene object, None for a curve."""
    if obj["typology"] == SOLID:
        return kernel.solid_of(obj["solid"])
    if obj["typology"] != BOX:
        return None
    width, depth, height = obj["extent"]
    model = kernel.prism([[0, 0], [width, 0], [width, depth], [0, depth]], height)
    model.V = [turned(obj["yaw"], obj["origin"], v) for v in model.V]
    return kernel.polyhedron(model.V, [[[model.E[e][0 if forward else 1] for e, forward in loop] for loop in loops] for _, _, loops in model.F])


def face_at(model, point):
    """🔍️ The face holding the point: in its plane, and inside by the crossing rule over all its loops."""
    for n, (origin, normal, loops) in enumerate(model.F):
        if abs(dot(sub(point, origin), normal)) > 1e-6:
            continue
        drop = max(range(3), key=lambda i: abs(normal[i]))
        flat = lambda p: [p[i] for i in range(3) if i != drop]
        x, y = flat(point)
        inside = False
        for loop in loops:
            for edge, _ in loop:
                (ax, ay), (bx, by) = (flat(model.V[v]) for v in model.E[edge])
                if (ay > y) != (by > y) and x < ax + (y - ay) / (by - ay) * (bx - ax):
                    inside = not inside
        if inside:
            return n
    raise AssertionError(f"no face holds {point}")


def refused(code):
    return {"refused": code}


def expected(objects, shape, picks, size):
    if not picks:
        return None
    by_id = {obj["id"]: obj for obj in objects}
    if any(pick["kind"] == "object" or model_of(by_id[pick["object"]]) is None for pick in picks):
        return refused("pick-solid-edges")
    if len({pick["object"] for pick in picks}) > 1:
        return refused("edges-one-solid")
    model = model_of(by_id[picks[0]["object"]])
    edges = []
    for pick in picks:
        if pick["kind"] == "edge":
            edges.append(kernel.find(model, pick["at"]))
            last = edges[-1:]
            a, b = (model.V[v] for v in model.E[edges[-1]])
            assert norm(sub(mul(add(a, b), 0.5), pick["at"])) < 1e-9, pick
            continue
        loops = model.F[face_at(model, pick["at"])][2]
        if len(loops) > 1:
            return refused("pick-solid-edges")
        last = [edge for edge, _ in loops[0]]
        edges += last
    try:
        plan = kernel.analyse(model, edges, shape)
    except kernel.Refused as refusal:
        return refused(str(refusal))
    largest = kernel.limit(model, plan)
    ranked = lambda point: [round(axis, 6) + 0.0 for axis in point]
    held = max(last, key=lambda edge: ranked(mul(add(*(model.V[v] for v in model.E[edge])), 0.5)))
    ends = [model.V[v] for v in model.E[held]]
    origin, along = mul(add(*ends), 0.5), unit(sub(ends[1], ends[0]))
    patch = plan["patches"][held]
    rates = []
    for tangency in patch["t"]:
        reach = sub(tangency, patch["p"])
        rates.append(mul(sub(reach, mul(along, dot(reach, along))), 1 / plan["base"]))
    steep = [abs(unit(rate)[2]) for rate in rates]
    rate = rates[steep.index(min(steep))] if abs(steep[0] - steep[1]) > 1e-9 else max(rates, key=lambda rate: ranked(unit(rate)))
    lines = []
    if size <= largest:
        for _, face, a, wa, b, wb in kernel.rates(model, plan):
            if face is not None:
                lines.append([add(a, mul(wa, size)), add(b, mul(wb, size))])
    turns = [plan["patches"][edge]["s"] for edge in plan["sel"]]
    return {
        "count": len(plan["sel"]),
        "length": sum(norm(sub(model.V[model.E[e][1]], model.V[model.E[e][0]])) for e in plan["sel"]),
        "outward": turns.count(1),
        "inward": turns.count(-1),
        "largest": largest,
        "grip": {"origin": origin, "direction": unit(rate), "perSize": norm(rate)},
        "lines": lines,
    }


def edge(name, at):
    return {"object": name, "kind": "edge", "at": at}


def face(name, at):
    return {"object": name, "kind": "face", "at": at}


BLOCK = [box("block", [0, 0, 0], [4, 3, 2])]
TOP = [[2, 0, 2], [4, 1.5, 2], [2, 3, 2], [0, 1.5, 2]]
BOTTOM = [[x, y, 0] for x, y, _ in TOP]
UPRIGHT = [[0, 0, 1], [4, 0, 1], [4, 3, 1], [0, 3, 1]]
TURNED = [box("turned", [1, 2, 0], [4, 3, 2], 0.5)]
SCENES = {
    "block": {"objects": BLOCK},
    "turned block": {"objects": TURNED},
    "angle": {"objects": [{"id": "angle", "typology": SOLID, "solid": kernel.ANGLE}]},
    "notch": {"objects": [{"id": "notch", "typology": SOLID, "solid": kernel.NOTCH}]},
    "block and rail": {"objects": BLOCK + [{"id": "rail", "typology": CURVE, "points": [[0, 5, 0], [4, 5, 0]]}]},
    "two blocks": {"objects": BLOCK + [box("other", [6, 0, 0], [2, 2, 2])]},
}
ONE = [edge("block", TOP[0])]
TABLE = [
    ("one edge", "block", "fillet", ONE, 0.5),
    ("four top edges by picking the top face", "block", "fillet", [face("block", [2, 1.5, 2])], 0.5),
    ("two edges meet in a mitre", "block", "fillet", [edge("block", TOP[0]), edge("block", TOP[1])], 0.5),
    ("all twelve edges", "block", "fillet", [edge("block", at) for at in UPRIGHT + TOP + BOTTOM], 0.5),
    ("one edge of a turned box", "turned block", "fillet", [edge("turned", turned(0.5, [1, 2, 0], [2, 0, 2]))], 0.5),
    ("the inward edge of an L prism", "angle", "fillet", [edge("angle", [2, 2, 0.5])], 0.5),
    ("chamfer of one edge", "block", "chamfer", ONE, 0.5),
    ("chamfer of the four top edges", "block", "chamfer", [face("block", [2, 1.5, 2])], 0.3),
    ("a size beyond the largest draws nothing", "block", "fillet", [face("block", [2, 1.5, 2])], 1.6),
    ("an inward and an outward edge at one corner", "notch", "fillet", [edge("notch", [2, 2, 3]), edge("notch", [3, 2, 4])], 0.3),
    ("a curve among the picks", "block and rail", "fillet", [edge("block", TOP[0]), edge("rail", [2, 5, 0])], 0.5),
    ("a whole box object picked", "block", "fillet", [{"object": "block", "kind": "object", "at": [2, 1.5, 1]}], 0.5),
    ("edges of two boxes", "two blocks", "chamfer", [edge("block", TOP[0]), edge("other", [7, 0, 2])], 0.5),
    ("no picks", "block", "fillet", [], 0.5),
]


def near(a, b):
    number = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
    if number(a) and number(b):
        return abs(a - b) <= 1e-9 * max(1, abs(a))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(near(a[key], b[key]) for key in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(near, a, b))
    return a == b


def main():
    cases = [{"name": name, "scene": scene, "shape": shape, "picks": picks, "size": size, "expect": expected(SCENES[scene]["objects"], shape, picks, size)} for name, scene, shape, picks, size in TABLE]
    head = {"schema": "cad.interaction-spec.edge-blends", "note": "Written by 🐍️oracle.py. `at` is the middle of a picked edge or a point inside a picked face; a face stands for the edges around it. `expect` is what scene.edgeBlend finds (null without picks); `lines` are the two border lines of every blended edge at `size`, as a set, direction free, tolerance 1e-6.", "scenes": SCENES}
    dump = lambda value: json.dumps(value, ensure_ascii=False)
    text = dump(head)[:-1] + ', "cases": [\n' + ",\n".join(dump(case) for case in cases) + "\n]}\n"
    path = HERE.with_name("🔣️.json")
    if "--write" in sys.argv:
        path.write_text(text, encoding="utf8")
    if not near(json.loads(path.read_text(encoding="utf8")), json.loads(text)):
        print("the table differs from the oracle: run --write")
        return 1
    print(f"{len(cases)} session blends agree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
