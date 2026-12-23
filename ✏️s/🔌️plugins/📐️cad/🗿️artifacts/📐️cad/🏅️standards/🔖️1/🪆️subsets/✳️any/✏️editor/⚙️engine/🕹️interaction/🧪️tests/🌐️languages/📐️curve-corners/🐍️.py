"""📐️ Independent oracle of the curve fillet and chamfer rule, in the complex plane.

The two curves meet at their nearest pair of ends; both end segments are straight and are extended or trimmed to where their
lines cross. A corner beyond a far end is refused as `corner-unreached`. A leg reaches from the corner to the far end of its
segment; the tangent length is `radius / tan(angle / 2)` (chamfer: the distance) and a tangent longer than a leg is refused
as `corner-too-large` with the largest size that fits: `min(legs) * tan(angle / 2)` (chamfer: `min(legs)`), floored to three decimals.

Usage: `python3 -I 🐍️.py [--write|--check]`
"""
import cmath
import json
import math
import pathlib
import sys

FIXTURE = pathlib.Path(__file__).resolve().parents[2] / "🧫️fixtures/📐️curve-corners/🔣️.json"
MESSAGES = {"corner-too-large": {"en": "the corner size exceeds the curves; the largest that fits is {largest}", "de": "das Eckmaß ist größer als die Kurven; höchstens {largest}"},
            "corner-unreached": {"en": "the curves do not reach the corner from their near ends", "de": "die Kurven erreichen die Ecke nicht von ihren nahen Enden"}}
LOW = 119.7654
CURVES = {
    "gap": ([(100, 0), (103, 0)], [(104, 1), (104, 4)]),
    "gap, second curve drawn towards the corner": ([(100, 0), (103, 0)], [(104, 4), (104, 1)]),
    "crossing overshoot": ([(110, 0), (115, 0)], [(114, -1), (114, 3)]),
    "steep": ([(LOW, 0), (123, 0)], [(123.2, 0.6), (120, 3)]),
    "beyond the far end": ([(130, 0), (131.2, 0.4)], [(132.6, 0.1), (133.8, 0.9)]),
}
ROWS = (("gap", "fillet", 1), ("gap", "chamfer", 1.5), ("gap, second curve drawn towards the corner", "fillet", 1), ("crossing overshoot", "fillet", 1), ("crossing overshoot", "chamfer", 1),
        ("crossing overshoot", "fillet", 3.5), ("crossing overshoot", "chamfer", 3.001), ("steep", "fillet", 1.411), ("steep", "fillet", 1.412), ("steep", "chamfer", 4.234),
        ("steep", "chamfer", 4.235), ("gap", "fillet", 5), ("beyond the far end", "fillet", 0.2), ("beyond the far end", "chamfer", 0.2))


def plain(z):
    return [z.real, z.imag, 0]


def corner(first, second):
    """The far ends, the crossing of the two end segments, the unit directions to the far ends, the legs and the angle."""
    a, b = [[complex(*p) for p in curve] for curve in (first, second)]
    a, b = min(((x, y) for x in (a, a[::-1]) for y in (b, b[::-1])), key=lambda pair: abs(pair[0][-1] - pair[1][0]))
    far_a, near_a, near_b, far_b = a[-2], a[-1], b[0], b[1]
    u, v = near_a - far_a, far_b - near_b
    cross = (u.conjugate() * v).imag
    share = ((near_b - far_a).conjugate() * v).imag / cross
    at = far_a + share * u
    along_second = ((at - near_b) / v).real
    if share < 0 or along_second > 1:
        return None
    to_a, to_b = far_a - at, far_b - at
    return far_a, far_b, at, to_a / abs(to_a), to_b / abs(to_b), abs(to_a), abs(to_b), abs(cmath.phase(to_b / to_a))


def expected(first, second, kind, size):
    found = corner(first, second)
    if found is None:
        return {"refusal": "corner-unreached"}
    far_a, far_b, at, to_a, to_b, leg_a, leg_b, angle = found
    reach = math.tan(angle / 2) if kind == "fillet" else 1
    tangent = size / reach
    if tangent > min(leg_a, leg_b) + 1e-9:
        return {"refusal": "corner-too-large", "largest": math.floor(min(leg_a, leg_b) * reach * 1000 + 1e-6) / 1000}
    start, end = at + to_a * tangent, at + to_b * tangent
    out = {"ends": [plain(far_a), plain(far_b)], "corner": plain(at), "tangentPoints": [plain(start), plain(end)]}
    if kind == "chamfer":
        out["length"] = leg_a + leg_b - 2 * tangent + abs(end - start)
    else:
        bisector = (to_a + to_b) / abs(to_a + to_b)
        center = at + bisector * size / math.sin(angle / 2)
        assert math.isclose(abs(start - center), size) and math.isclose(abs(end - center), size), "the arc is tangent to both legs"
        out.update({"center": plain(center), "radius": size, "sweep": math.pi - angle, "length": leg_a + leg_b - 2 * tangent + size * (math.pi - angle)})
    return out


def build():
    cases = [{"name": f"{kind} {size}: {curves}", "kind": kind, "size": size, "first": [[x, y, 0] for x, y in CURVES[curves][0]], "second": [[x, y, 0] for x, y in CURVES[curves][1]], "expect": expected(*CURVES[curves], kind, size)} for curves, kind, size in ROWS]
    return {"schema": "cad.curve-corners/1", "tolerance": 1e-9, "messages": MESSAGES, "cases": cases}


def close(a, b):
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(map(close, a, b))
    return math.isclose(a, b, abs_tol=1e-9) if isinstance(a, (int, float)) else a == b


def main(argv):
    if argv[:1] == ["--write"]:
        data = build()
        rows = ",\n".join("  " + json.dumps(case, ensure_ascii=False) for case in data.pop("cases"))
        head = "".join(f" {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)},\n" for k, v in data.items())
        FIXTURE.write_text("{\n" + head + ' "cases": [\n' + rows + "\n ]\n}\n", encoding="utf8")
        return 0
    fixture, ours = json.loads(FIXTURE.read_text(encoding="utf8")), build()
    agree = close(fixture, ours)
    print(f"{len(ours['cases'])} cases " + ("agree" if agree else "differ"))
    return 0 if agree else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
