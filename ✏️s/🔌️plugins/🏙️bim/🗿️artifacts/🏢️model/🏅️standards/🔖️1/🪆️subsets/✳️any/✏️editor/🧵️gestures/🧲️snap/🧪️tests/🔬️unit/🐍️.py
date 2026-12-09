#!/usr/bin/env python3
"""🧲️ Third-party ORACLE (numpy + shapely) for the snap targets of the demo room.

The subject (Rust, `gestures/🧲️snap`) picks a corner, midpoint, edge point, grid intersection, grid line point or a 45 degree direction for a raw pointer. This file recomputes
the exact expected points with libraries that have never seen this repository: `shapely` projects a pointer onto a wall axis, `numpy` solves the grid intersection and projects
onto the nearest multiple of 45 degrees. The result is committed beside it in `🔣️.json` and the Rust unit test reads the same file.

    python 🐍️.py write
    python 🐍️.py check

@see ../../🦀️.rs — the snap under test
"""

import json
import sys
from pathlib import Path

import numpy as np
from shapely.geometry import LineString, Point

WALLS = {"w-south": ((0.0, 0.0), (8.0, 0.0)), "w-east": ((8.0, 0.0), (8.0, 6.0)), "w-north": ((8.0, 6.0), (0.0, 6.0)), "w-west": ((0.0, 6.0), (0.0, 0.0))}
"""🏠️ The axes of the room fixture."""

GRIDS = {"g-a": ((-1.0, 3.0), (9.0, 3.0)), "g-1": ((2.0, -1.0), (2.0, 7.0))}
"""📐️ The grid lines the precision test adds to the room."""

ANCHOR = (1.0, 1.0)
"""⚓️ The anchor of the orthogonal queries."""

TOLERANCE = 0.1


def endpoint(raw):
    """📍️ The nearest wall end."""
    ends = np.array([point for axis in WALLS.values() for point in axis])
    return [float(value) for value in ends[np.argmin(np.linalg.norm(ends - raw, axis=1))]]


def midpoint(raw):
    """📍️ The nearest wall midpoint."""
    mids = np.array([(np.array(a) + np.array(b)) / 2 for a, b in WALLS.values()])
    return [float(value) for value in mids[np.argmin(np.linalg.norm(mids - raw, axis=1))]]


def edge(raw):
    """📍️ The nearest point on any wall axis, by shapely."""
    best = min((LineString(axis) for axis in WALLS.values()), key=lambda line: line.distance(Point(raw)))
    return [float(value) for value in best.interpolate(best.project(Point(raw))).coords[0]]


def intersection(first, second):
    """✖️ The crossing of two grid carriers, by numpy."""
    (a, b), (c, d) = (np.array(first[0]), np.array(first[1])), (np.array(second[0]), np.array(second[1]))
    t, _ = np.linalg.solve(np.column_stack((b - a, c - d)), c - a)
    return [float(value) for value in a + t * (b - a)]


def on_grid(raw, line):
    """📍️ The projection onto a grid carrier, by shapely."""
    carrier = LineString(line)
    return [float(value) for value in carrier.interpolate(carrier.project(Point(raw))).coords[0]]


def orthogonal(raw):
    """🧭️ The projection onto the nearest multiple of 45 degrees through the anchor."""
    delta = np.array(raw) - np.array(ANCHOR)
    angle = np.round(np.arctan2(delta[1], delta[0]) / (np.pi / 4)) * (np.pi / 4)
    direction = np.array([np.cos(angle), np.sin(angle)])
    return [float(value) for value in np.array(ANCHOR) + direction * float(delta @ direction)]


def table():
    """🪞️ Every query with its kind and exact expected point."""
    rows = []

    def add(name, raw, kind, point):
        rows.append({"name": name, "raw": list(raw), "kind": kind, "point": [round(value, 12) for value in point]})

    for corner, raw in (("south-west", (0.05, 0.04)), ("south-east", (7.96, 0.03)), ("north-east", (8.02, 5.97)), ("north-west", (0.04, 6.05))):
        add("endpoint-" + corner, raw, "Endpoint", endpoint(raw))
    for name, raw in (("south", (4.03, 0.02)), ("east", (8.02, 3.04)), ("north", (3.97, 6.03)), ("west", (0.03, 2.96))):
        add("midpoint-" + name, raw, "Midpoint", midpoint(raw))
    for name, raw in (("south", (2.0, 0.05)), ("east", (7.97, 4.9)), ("north", (6.0, 5.95)), ("west", (0.04, 1.5))):
        add("edge-" + name, raw, "Edge", edge(raw))
    for raw in ((2.05, 3.04), (2.03, 2.96)):
        add("intersection-%.2f-%.2f" % raw, raw, "Intersection", intersection(*GRIDS.values()))
    for name, raw, line in (("g-a", (5.0, 3.05), GRIDS["g-a"]), ("g-1", (2.04, 4.5), GRIDS["g-1"])):
        add("grid-" + name, raw, "Grid", on_grid(raw, line))
    for name, raw in (("horizontal", (4.0, 1.04)), ("vertical", (1.03, 4.0)), ("diagonal", (4.0, 4.05)), ("anti-diagonal", (-2.0, 4.02))):
        add("orthogonal-" + name, raw, "Orthogonal", orthogonal(raw))
    return rows


def main(arguments):
    """🏃️ `check` compares the committed table with the oracle; `write` regenerates it."""
    target = Path(__file__).resolve().parent / "🔣️.json"
    computed = {"tolerance": TOLERANCE, "anchor": list(ANCHOR), "queries": table()}
    if arguments[0] == "write":
        target.write_text(json.dumps(computed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    elif json.loads(target.read_text(encoding="utf-8")) != computed:
        print("[FAIL] the committed table differs from the oracle")
        return 1
    print("numpy %s: %d queries; %s: oracle agrees" % (np.__version__, len(computed["queries"]), arguments[0]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
