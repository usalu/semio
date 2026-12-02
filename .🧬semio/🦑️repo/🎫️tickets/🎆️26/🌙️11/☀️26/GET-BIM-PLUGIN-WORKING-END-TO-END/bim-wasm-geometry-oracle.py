import argparse
import json
from collections import defaultdict
from pathlib import Path

from shapely import STRtree, make_valid
from shapely.geometry import Polygon
from shapely.ops import polygonize, unary_union


parser = argparse.ArgumentParser()
parser.add_argument("capture", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
document = json.loads(args.capture.read_text())
records = [json.loads(message.removeprefix("[BIM geometry] ")) for message in document["messages"] if message.startswith("[BIM geometry] ")]
chunks = defaultdict(list)
contour_chunks = defaultdict(list)
for record in records:
    if record["event"] == "input":
        chunks[record["number"]].append((record["start"], record["data"]))
    if record["event"] == "contours":
        contour_chunks[record["unionCount"]].append((record["start"], record["data"]))

cases = []
for record in records:
    if record["event"] != "run":
        continue
    pieces = sorted(contour_chunks.get(record["unionCount"], ()))
    raw_contours = bool(pieces)
    if not raw_contours:
        pieces = sorted(chunks.get(record["number"], ()))
    if not pieces:
        continue
    assert [start for start, _ in pieces] == list(range(0, 8192 * len(pieces), 8192)), record["number"]
    operands = json.loads("".join(chunk for _, chunk in pieces))
    if raw_contours:
        if any(operand is None or any(ring is None or len(ring) < 3 for ring in operand) for operand in operands):
            continue
        rings = [ring for operand in operands for ring in operand]
        polygons = [Polygon(ring) for ring in rings]
        valid = [polygon.is_valid for polygon in polygons]
        assert all(valid), "The winding oracle requires simple polygons"
        signed = [1 if polygon.exterior.is_ccw else -1 for polygon in polygons]
        index = STRtree(polygons)
        regions = polygonize(unary_union([polygon.boundary for polygon in polygons]))
        union = unary_union([region for region in regions if sum(signed[ring] for ring in index.query(region.representative_point(), predicate="within"))])
        vertices = [len(ring) for ring in rings]
    else:
        if any(operand is None or any(region["outer"] is None or region["holes"] is None or any(hole is None for hole in region["holes"]) for region in operand) for operand in operands):
            continue
        polygons = [Polygon(region["outer"], region["holes"]) for operand in operands for region in operand]
        valid = [polygon.is_valid for polygon in polygons]
        union = unary_union([polygon if is_valid else make_valid(polygon) for polygon, is_valid in zip(polygons, valid, strict=True)])
        vertices = [len(region["outer"]) + sum(len(hole) for hole in region["holes"]) for operand in operands for region in operand]
    parts = list(union.geoms) if hasattr(union, "geoms") else [union]
    areas = [part for part in parts if part.geom_type == "Polygon"]
    index = STRtree(polygons)
    case = {
        "body": record["body"],
        "number": record["number"],
        "unionCount": record["unionCount"],
        "vertices": vertices,
        "invalidInputRegions": [index for index, valid_region in enumerate(valid) if not valid_region],
        "meetingPairs": int(sum(sum(other > key for other in index.query(polygon, predicate="intersects")) for key, polygon in enumerate(polygons))),
        "area": union.area,
        "components": len(areas),
        "holes": sum(len(part.interiors) for part in areas),
        "bounds": union.bounds,
        "operands": operands,
    }
    cases.append(case)
if not cases:
    raise SystemExit("No complete geometry probe case")
args.output.write_text(json.dumps(cases, indent=2))
for case in cases[-12:]:
    print(json.dumps({**{key: value for key, value in case.items() if key not in {"operands", "vertices"}}, "contours": len(case["vertices"]), "vertices": sum(case["vertices"])}))
