"""🧭️ Independent second implementation of construction planes (Gram-Schmidt and frame mapping); writes `🔣️.json` beside it."""
import json
import pathlib


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def unit(a):
    length = dot(a, a) ** 0.5
    return [side / length for side in a]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


cases = []
for name, origin, along, toward in [
    ("front", [0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 0.0, 5.0]),
    ("raised", [1.0, 2.0, 3.0], [1.0, 5.0, 3.0], [-4.0, 2.0, 3.0]),
    ("tilted", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    ("upside-down", [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
]:
    x = unit(sub(along, origin))
    side = sub(toward, origin)
    y = unit(sub(side, [dot(side, x) * value for value in x]))
    normal = cross(x, y)
    probe = [4.0, -1.0, 2.0]
    local = [dot(sub(probe, origin), axis) for axis in (x, y, normal)]
    cases.append({"name": name, "origin": origin, "along": along, "toward": toward, "xAxis": x, "yAxis": y, "normal": normal, "probe": probe, "local": local})
pathlib.Path(__file__).with_name("🔣️.json").write_text(json.dumps({"schema": "cad.work-planes/1", "cases": cases}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
