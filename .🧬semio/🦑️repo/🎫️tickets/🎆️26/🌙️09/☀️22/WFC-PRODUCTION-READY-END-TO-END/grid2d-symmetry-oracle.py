#!/usr/bin/env python3
"""Independent oracle of the grid2d tile symmetry classes and the adjacency rules they imply.

It shares no code and no matrices with the Rust implementation: every class is a 3x3 glyph, the eight
D4 elements are plain grid rewrites, a class' stabiliser is whatever elements leave its glyph unchanged
(so the orbit size is DERIVED, then checked against the Simple Tiled Model cardinalities of
mxgmn/WaveFunctionCollapse: X=1, I=2, \\=2, T=4, L=4, F=8), and a direction's image under an element is
read off by moving a marker through the same rewrite.

    grid2d-symmetry-oracle.py            check the committed fixture, exit 1 on any difference
    grid2d-symmetry-oracle.py --write    regenerate the fixture's derived rows from its cases
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

GLYPHS = {
    "x": [[0, 1, 0], [1, 1, 1], [0, 1, 0]],
    "i": [[0, 1, 0], [0, 1, 0], [0, 1, 0]],
    "diagonal": [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
    "t": [[1, 1, 1], [0, 1, 0], [0, 1, 0]],
    "l": [[1, 0, 0], [1, 0, 0], [1, 1, 1]],
    "f": [[1, 1, 0], [0, 1, 1], [0, 1, 0]],
    "none": [[1, 1, 0], [0, 1, 1], [0, 1, 0]],
}
CARDINALITY = {"x": 1, "i": 2, "diagonal": 2, "t": 4, "l": 4, "f": 8, "none": 8}
STEP = {"LEFT": (-1, 0), "RIGHT": (1, 0), "TOP": (0, -1), "BOTTOM": (0, 1)}
ORDER = ["LEFT", "RIGHT", "TOP", "BOTTOM"]
OPPOSITE = {"LEFT": "RIGHT", "RIGHT": "LEFT", "TOP": "BOTTOM", "BOTTOM": "TOP"}


def rot90(g):
    return [list(row) for row in zip(*g[::-1])]


def flip_h(g):
    return [row[::-1] for row in g]


def flip_v(g):
    return g[::-1]


def transpose(g):
    return [list(row) for row in zip(*g)]


def compose(*fs):
    def run(g):
        for f in fs:
            g = f(g)
        return g

    return run


ELEMENTS = {
    "identity": lambda g: [list(row) for row in g],
    "rot90": rot90,
    "rot180": compose(rot90, rot90),
    "rot270": compose(rot90, rot90, rot90),
    "flip_h": flip_h,
    "flip_v": flip_v,
    "flip_diagonal": transpose,
    "flip_anti_diagonal": compose(transpose, rot90, rot90),
}


def stabilizer(symmetry):
    glyph = GLYPHS[symmetry]
    return {name for name, element in ELEMENTS.items() if element(glyph) == glyph}


def image(element, direction):
    marker = [[0] * 3 for _ in range(3)]
    dx, dy = STEP[direction]
    marker[1 + dy][1 + dx] = 1
    moved = ELEMENTS[element](marker)
    (y, x), = [(y, x) for y in range(3) for x in range(3) if moved[y][x]]
    return next(name for name, step in STEP.items() if step == (x - 1, y - 1))


def normal(a, direction, b):
    return min((a, ORDER.index(direction), b), (b, ORDER.index(OPPOSITE[direction]), a))


def readable(key):
    return [key[0], ORDER[key[1]], key[2]]


def derive(case):
    classes = {tile["id"]: tile.get("symmetry", "none") for tile in case["tiles"]}
    decided = {normal(r["tileAId"], r["direction"], r["tileBId"]) for r in case["rules"]}
    derived = set()
    for rule in case["rules"]:
        if not rule["allowed"] or rule["tileAId"] not in classes or rule["tileBId"] not in classes:
            continue
        shared = stabilizer(classes[rule["tileAId"]]) & stabilizer(classes[rule["tileBId"]])
        for element in shared:
            key = normal(rule["tileAId"], image(element, rule["direction"]), rule["tileBId"])
            if key not in decided:
                derived.add(key)
    return sorted(readable(key) for key in derived)


def main():
    path = Path(sys.argv[-1]) if sys.argv[-1].endswith(".json") else None
    if path is None:
        root = Path(__file__).resolve()
        while not (root / "CLAUDE.md").exists():
            root = root.parent
        path = root / "✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️grid2d-symmetry/🔣️.json"
    for symmetry, expected in CARDINALITY.items():
        assert 8 // len(stabilizer(symmetry)) == expected, (symmetry, len(stabilizer(symmetry)))
    fixture = json.loads(path.read_text(encoding="utf-8"))
    failures = 0
    for case in fixture["cases"]:
        got = derive(case)
        if "--write" in sys.argv:
            case["derived"] = got
        elif got != case["derived"]:
            failures += 1
            print("DIFF", case["id"], got, case["derived"])
    if "--write" in sys.argv:
        fixture["cardinality"] = {name: 8 // len(stabilizer(name)) for name in CARDINALITY}
        path.write_text(json.dumps(fixture, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    assert fixture["cardinality"] == CARDINALITY, fixture["cardinality"]
    print("cases", len(fixture["cases"]), "failures", failures)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
