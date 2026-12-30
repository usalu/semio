"""Independent rational reference for the cube fixture: standard library only, no code shared with either twin."""
import json, sys
from fractions import Fraction

def cube_text(dimensions, size, rows, extra=(), title=None):
    lines = ([f'TITLE "{title}"'] if title else []) + [f"LUT_{dimensions}D_SIZE {size}"] + list(extra) + [" ".join(str(v) for v in row) for row in rows]
    return "\n".join(lines) + "\n"

def position(value, low, high, size):
    x = (Fraction(value, 255) - low) / (high - low)
    return min(max(x, 0), 1) * (size - 1)

def reference(dimensions, size, low, high, entries, color):
    at = [position(color[c], low[c], high[c], size) for c in range(3)]
    cell = [min(int(p), size - 2) for p in at]
    part = [p - i for p, i in zip(at, cell)]
    if dimensions == 1:
        value = lambda c: entries[cell[c]][c] * (1 - part[c]) + entries[cell[c] + 1][c] * part[c]
    else:
        order = sorted(range(3), key=lambda a: -part[a])
        corner = list(cell)
        points = [tuple(corner)]
        for axis in order:
            corner[axis] += 1
            points.append(tuple(corner))
        ranked = [part[a] for a in order]
        weights = [1 - ranked[0], ranked[0] - ranked[1], ranked[1] - ranked[2], ranked[2]]
        value = lambda c: sum(w * entries[r + size * g + size * size * b][c] for w, (r, g, b) in zip(weights, points))
    return [int(value(c) + Fraction(1, 2)) for c in range(3)]

COLORS = [[0, 0, 0], [255, 255, 255], [128, 64, 200], [1, 254, 127], [200, 100, 50], [33, 33, 33], [255, 0, 128]]

def lookup(name, dimensions, size, rows, low=(0, 0, 0), high=(1, 1, 1), extra=(), title=""):
    entries = [[int(min(max(Fraction(str(v)), 0), 1) * 255 + Fraction(1, 2)) for v in row] for row in rows]
    low_f, high_f = [Fraction(str(v)) for v in low], [Fraction(str(v)) for v in high]
    return {"name": name, "text": cube_text(dimensions, size, rows, extra, title or None), "title": title, "dimensions": dimensions, "size": size,
            "domainMin": [int(v * 1000000) for v in low_f], "domainMax": [int(v * 1000000) for v in high_f],
            "table": [v for row in entries for v in row],
            "samples": [{"color": c, "expected": reference(dimensions, size, low_f, high_f, entries, c)} for c in COLORS]}

def grid(size, law):
    return [law(r / (size - 1), g / (size - 1), b / (size - 1)) for b in range(size) for g in range(size) for r in range(size)]

def round6(row):
    return [round(v, 6) for v in row]

lookups = [
    lookup("identity 2", 3, 2, [round6(r) for r in grid(2, lambda r, g, b: (r, g, b))], title="Identity"),
    lookup("swap and lift 3", 3, 3, [round6(r) for r in grid(3, lambda r, g, b: (b * b, 0.25 + r / 2, g))], title="Swap"),
    lookup("inverted 2 over a wide domain", 3, 2, [round6(r) for r in grid(2, lambda r, g, b: (1 - r, 1 - g, 1 - b))], (-0.5, 0, 0.25), (1.5, 2, 0.75),
           ("# comment", "", "DOMAIN_MIN -0.5 0 0.25", "DOMAIN_MAX 1.5 2.0 0.75")),
    lookup("tone curves 5", 1, 5, [[0, 0, 1], [0.1, 0.5, 0.75], [0.25, 0.75, 0.5], [0.6, 0.9, 0.25], [1, 1, 0]], title="Curves"),
    lookup("curves over an input range", 1, 3, [[0, 0, 0], [0.75, 0.5, 0.25], [1, 1, 1]], (0.2, 0.2, 0.2), (0.8, 0.8, 0.8), ("LUT_1D_INPUT_RANGE 0.2 0.8",)),
]

two = "LUT_3D_SIZE 2\n" + "0 0 0\n" * 8
refused = [
    ("", 0, "incomplete"),
    ("0 0 0\n", 1, "size"),
    ("LUT_3D_SIZE 1\n", 1, "size"),
    ("LUT_3D_SIZE 66\n", 1, "size"),
    ("LUT_1D_SIZE 16385\n", 1, "size"),
    ("LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n", 2, "secondSize"),
    ("LUT_3D_SIZE 2\n0 0 0\n", 2, "incomplete"),
    (two + "0 0 0\n", 10, "tooManyRows"),
    ("LUT_3D_SIZE 2\n# c\n0 0\n", 3, "row"),
    ("LUT_3D_SIZE 2\n0 0 1e999\n", 2, "row"),
    ("LUT_3D_SIZE 2\n0 0 0 0\n", 2, "row"),
    ("LUT_3D_SIZE 2\nSHAPER 1\n", 2, "unknownKeyword"),
    ("LUT_3D_SIZE 2\n0 0 0\nDOMAIN_MAX 1 1 1\n", 3, "keywordAfterRows"),
    ("DOMAIN_MIN 0 0\n", 1, "domain"),
    ("DOMAIN_MAX 65 1 1\n", 1, "domain"),
    ("DOMAIN_MAX 0 1 1\n" + two, 1, "domain"),
    ("TITLE " + "x" * 1100 + "\n", 1, "lineTooLong"),
]
previous = json.load(open(sys.argv[1], encoding="utf-8"))
previous["lookups"] = lookups
previous["refused"] = [{"text": t, "line": l, "fault": f} for t, l, f in refused]
json.dump(previous, open(sys.argv[1], "w", encoding="utf-8"), indent=1, ensure_ascii=False)
