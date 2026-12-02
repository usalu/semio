#!/usr/bin/env python3
"""🧭 Independently compare original and exactly cancelled captured contour boundaries."""
import collections
import json
import sys
import time
from pathlib import Path
from shapely import STRtree
from shapely.geometry import LineString, Polygon
from shapely.ops import polygonize, unary_union

capture = Path(__file__).parent / "🗑️generated/bim-wasm-geometry-capture-angular.json"
document = json.loads(capture.read_text())
groups = collections.defaultdict(list)
for message in document["messages"]:
    if not message.startswith("[BIM geometry] "):
        continue
    row = json.loads(message.removeprefix("[BIM geometry] "))
    if row.get("event") == "contours" and row.get("unionCount") in (394, 424, 524):
        groups[row["unionCount"]].append((row["start"], row["data"]))

for number in map(int, sys.argv[1:] or ["394", "424", "524"]):
    started = time.monotonic()
    chunks = sorted(groups[number])
    assert [i for i, _ in chunks] == list(range(0, 8192 * len(chunks), 8192))
    operands = json.loads("".join(text for _, text in chunks))
    rings = [ring for operand in operands for ring in operand]
    polygons = [Polygon(ring) for ring in rings]
    assert all(p.is_valid and not p.is_empty and p.area > 0 for p in polygons), number
    signs = [1 if p.exterior.is_ccw else -1 for p in polygons]
    index = STRtree(polygons)
    balance = collections.Counter()
    original = []
    for ring in rings:
        points = [tuple(point) for point in ring]
        for a, b in zip(points, points[1:] + points[:1]):
            if a == b:
                continue
            original.append(LineString((a, b)))
            key = (a, b) if a < b else (b, a)
            balance[key] += 1 if a < b else -1
    reduced = [LineString(edge) for edge, count in balance.items() if count]
    def classified(lines):
        faces = polygonize(unary_union(lines))
        selected = []
        for face in faces:
            probe = face.representative_point()
            if sum(signs[i] for i in index.query(probe, predicate="within")) != 0:
                selected.append(face)
        return unary_union(selected), len(selected)
    before, before_faces = classified(original)
    after, after_faces = classified(reduced)
    parts = lambda geometry: list(geometry.geoms) if hasattr(geometry, "geoms") else [geometry]
    def topology(geometry):
        polygons = [p for p in parts(geometry) if p.geom_type == "Polygon"]
        return [len(polygons), sum(len(p.interiors) for p in polygons)]
    symmetric = before.symmetric_difference(after).area
    assert symmetric <= 1e-10 and topology(before) == topology(after), (number, symmetric, topology(before), topology(after))
    print(json.dumps({"unionCount": number, "rings": len(rings), "originalEdges": len(original), "reducedUniqueEdges": len(reduced), "sameDirectionMultiplicity": sum(max(0, abs(n)-1) for n in balance.values()), "inputOperands": len(operands), "facesBefore": before_faces, "facesAfter": after_faces, "areaBefore": before.area, "areaAfter": after.area, "symmetricDifferenceArea": symmetric, "topology": topology(before), "bounds": before.bounds, "seconds": round(time.monotonic()-started, 3)}), flush=True)
