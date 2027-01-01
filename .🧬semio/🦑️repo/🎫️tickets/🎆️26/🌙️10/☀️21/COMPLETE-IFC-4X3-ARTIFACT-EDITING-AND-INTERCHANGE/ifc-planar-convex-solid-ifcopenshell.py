"""🔬 Independently validates and tessellates a closed oblique IFC shell."""
import argparse
import json
import math
from pathlib import Path
import sys

parser = argparse.ArgumentParser()
parser.add_argument("fixture", type=Path)
parser.add_argument("packages", type=Path)
parser.add_argument("vectors", type=Path)
args = parser.parse_args()
sys.path.insert(0, str(args.packages.resolve()))

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

if ifcopenshell.version != "0.8.4":
    raise ValueError(f"Unqualified IfcOpenShell version {ifcopenshell.version}")
model = ifcopenshell.open(str(args.fixture))
logger = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, logger, express_rules=True)
settings = ifcopenshell.geom.settings()
settings.set("convert-back-units", True)
shape = ifcopenshell.geom.create_shape(settings, model.by_id(2600))
mesh = getattr(shape, "geometry", shape)
vertices = [tuple(mesh.verts[i:i+3]) for i in range(0, len(mesh.verts), 3)]
triangles = [tuple(mesh.faces[i:i+3]) for i in range(0, len(mesh.faces), 3)]


def signed_volume(triangle):
    (a, b, c), (d, e, f), (g, h, i) = [vertices[index] for index in triangle]
    return (a*(e*i-f*h) + b*(f*g-d*i) + c*(d*h-e*g))/6


volume = sum(map(signed_volume, triangles))
vectors = json.loads(args.vectors.read_text())
expected_points = sorted(tuple(point) for point in vectors["points"])
actual_points = sorted(set(tuple(round(value, 10) for value in point) for point in vertices))
print(json.dumps({
    "ifc_schema": model.schema_identifier,
    "ifcopenshell": ifcopenshell.version,
    "express_violations": len(logger.statements),
    "vertices": len(actual_points),
    "triangles": len(triangles),
    "source_volume": volume,
    "expected_source_volume": vectors["volume"],
    "matches_source_points": actual_points == expected_points,
    "extra_points": sorted(set(actual_points) - set(expected_points)),
    "missing_points": sorted(set(expected_points) - set(actual_points)),
}))
if logger.statements or actual_points != expected_points or not math.isclose(volume, vectors["volume"], abs_tol=1e-8):
    sys.exit(1)
