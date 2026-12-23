"""📐️ Recomputes mitred parts from the plan geometry alone: corners as intersections of offset edge lines,
volumes as shoelace outline area times height.

python3 -I 🐍️oracle.py [--check]  check
python3 -I 🐍️oracle.py --write    regenerate the fixture
@see interaction-richness-contract.md
"""
import json
import math
import pathlib
import sys

THICKNESS, HEIGHT, SMALLEST = 0.3, 3.0, 1e-6
LOOPS = {
    "closed 4x3": [(0, 0), (4, 0), (4, 3), (0, 3)],
    "45 degree corners": [(0, 0), (4, 0), (0, 4)],
    "120 degree corners": [(2 * math.cos(k * math.pi / 3), 2 * math.sin(k * math.pi / 3)) for k in range(6)],
}
SIDES = (("left", 0.0), ("centred", 0.15), ("right", 0.3))


def clean(value):
    return round(value, 9) + 0.0


def area(points):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1]))) / 2


def offset(points, d):
    lines = []
    for a, b in zip(points, points[1:] + points[:1]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        lines.append(((a[0] + d * dy / length, a[1] - d * dx / length), (dx, dy)))
    out = []
    for (p, r), (q, s) in zip(lines[-1:] + lines[:-1], lines):
        t = ((q[0] - p[0]) * s[1] - (q[1] - p[1]) * s[0]) / (r[0] * s[1] - r[1] * s[0])
        out.append((p[0] + t * r[0], p[1] + t * r[1]))
    return out


def loop(name, points, side, d):
    outer, inner = offset(points, d), offset(points, d - THICKNESS)
    parts, expected = [], []
    for i in range(len(points)):
        a, b = outer[i], outer[(i + 1) % len(points)]
        near, far = inner[i], inner[(i + 1) % len(points)]
        yaw = math.atan2(b[1] - a[1], b[0] - a[0])
        along = lambda p: (p[0] - a[0]) * math.cos(yaw) + (p[1] - a[1]) * math.sin(yaw)
        width = along(b)
        parts.append({"origin": [clean(a[0]), clean(a[1]), 0], "extent": [clean(width), THICKNESS, HEIGHT], "yaw": clean(yaw), "mitre": [clean(along(near)), clean(along(far) - width)]})
        quad = [a, b, far, near]
        corners = [[clean(x), clean(y), z] for z in (0.0, HEIGHT) for x, y in quad]
        expected.append({"corners": corners, "volume": clean(area(quad) * HEIGHT)})
    total = clean((area(outer) - area(inner)) * HEIGHT)
    return {"name": f"{name}, wall {side} of the line", "kind": "loop", "parts": parts, "expect": {"parts": expected, "total": total}}


def refused(name, width, mitre):
    return {"name": name, "kind": "refused", "part": {"origin": [0, 0, 0], "extent": [width, THICKNESS, HEIGHT], "mitre": mitre}, "expect": None}


def opening(name, left, right):
    host = {"id": "w", "typology": "building.building.wall", "origin": [0, 0, 0], "extent": [4, THICKNESS, HEIGHT], "yaw": 0, "mitre": [0.3, -0.3]}
    cut = {"origin": [left, -0.05, 0], "extent": [clean(right - left), 0.4, 2.0], "yaw": 0}
    outline = [(0, 0), (4, 0), (3.7, THICKNESS), (0.3, THICKNESS)]
    accepted = left >= 0.3 and right <= 3.7
    expected = {"accepted": accepted}
    if accepted:
        expected["volume"] = clean(area(outline) * HEIGHT - (right - left) * THICKNESS * 2.0)
    return {"name": name, "kind": "opening", "host": host, "opening": cut, "expect": expected}


def cases():
    out = [loop(name, points, side, d) for name, points in LOOPS.items() for side, d in SIDES]
    totals = [case["expect"]["total"] for case in out[:3]]
    assert all(math.isclose(a, b, abs_tol=1e-9) for a, b in zip(totals, (11.52, 12.6, 13.68))), totals
    out += [
        refused("the far face has no length left", 0.5, [0.25, -0.25]),
        refused("the far face is inverted", 0.5, [0.3, -0.3]),
        refused("one shift only", 4, [0.3]),
        refused("a shift that is no number", 4, ["a", 0]),
        refused("a mitre that is no list", 4, 0.3),
        opening("an opening beside the mitres", 1.0, 2.0),
        opening("an opening that ends where the mitre ends", 0.3, 1.0),
        opening("an opening inside the start mitre", 0.1, 1.1),
        opening("an opening inside the end mitre", 3.5, 3.9),
    ]
    return out


def rendered():
    dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(", ", ": "))
    head = {"schema": "cad.interaction-spec.mitred-parts", "note": "A part's mitre = [start, end] moves the far corners along the width. loop: corners and exact volume per part and their sum. refused: the part is invalid. opening: construct.hosted refuses an opening that overlaps a mitred end of its host.", "tolerance": 1e-6}
    return "{\n" + "".join(f"  {dump(k)}: {dump(v)},\n" for k, v in head.items()) + '  "cases": [\n' + ",\n".join("    " + dump(case) for case in cases()) + "\n  ]\n}\n"


if __name__ == "__main__":
    fixture = pathlib.Path(__file__).with_name("🔣️.json")
    if sys.argv[1:] == ["--write"]:
        fixture.write_text(rendered(), encoding="utf8")
    elif fixture.read_text(encoding="utf8") != rendered():
        sys.exit("the mitred parts differ from the recomputed ones; run with --write")
    print(f"{len(cases())} cases agree")
