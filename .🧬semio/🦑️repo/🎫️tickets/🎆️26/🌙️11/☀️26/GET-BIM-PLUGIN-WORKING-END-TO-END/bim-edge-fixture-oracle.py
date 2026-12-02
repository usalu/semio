#!/usr/bin/env python3
"""🔀 Independently audit edge cancellation cases against GEOS unions."""
import collections
import json
from pathlib import Path
from shapely.geometry import LineString, Polygon
from shapely.ops import polygonize, unary_union

path = Path("🧰️framework/🔨️modules/◻️2d/🧱️regions/🧪️tests/🧫️fixtures/🔀️edge-cancellation.json")
for case in json.loads(path.read_text())["cases"]:
    polygons = [Polygon(r["outer"], r["holes"]) for r in case["regions"]]
    assert all(p.is_valid for p in polygons), case["name"]
    expected = unary_union(polygons)
    balance = collections.Counter()
    for region in case["regions"]:
        for ring in [region["outer"], *region["holes"]]:
            points = [tuple(p) for p in ring]
            for a, b in zip(points, points[1:] + points[:1]):
                if a == b:
                    continue
                edge = (a,b) if a < b else (b,a)
                balance[edge] += 1 if a < b else -1
    count = sum(abs(n) for n in balance.values())
    edges = [LineString(edge) for edge, n in balance.items() if n]
    cells = list(polygonize(unary_union(edges)))
    rebuilt = unary_union([cell for cell in cells if expected.covers(cell.representative_point())])
    difference = expected.symmetric_difference(rebuilt).area
    assert count == case["edges"] and abs(expected.area - case["area"]) < 1e-12 and difference < 1e-12, (case["name"], count, expected.area, difference)
    print(json.dumps({"case":case["name"],"retainedEdgesWithMultiplicity":count,"area":expected.area,"symmetricDifferenceArea":difference}))
