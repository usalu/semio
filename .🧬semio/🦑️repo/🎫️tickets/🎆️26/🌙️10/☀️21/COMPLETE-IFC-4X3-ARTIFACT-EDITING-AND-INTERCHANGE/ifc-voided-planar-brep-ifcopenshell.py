"""🔬 Validates authored AdvancedBrepWithVoids topology and independently tessellates its shells."""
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
import ifcopenshell.util.shape
import ifcopenshell.validate

if ifcopenshell.version != "0.8.4":
    raise ValueError(f"Unqualified IfcOpenShell version {ifcopenshell.version}")
vectors = json.loads(args.vectors.read_text())
model = ifcopenshell.open(str(args.fixture))
solid = model.by_id(vectors["item"])
logger = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, logger, express_rules=True)
rule = "IfcAdvancedBrepWithVoids.VoidsHaveAdvancedFaces"
assert [row.get("attribute") for row in logger.statements] == [rule], logger.statements
assert all(face.is_a("IfcAdvancedFace") for shell in solid.Voids for face in shell.CfsFaces)
settings = ifcopenshell.geom.settings()
settings.set("convert-back-units", True)


def shell_mesh(shell, bounds, expected_volume):
    """🧊 Tessellates one source shell and checks its mesh bounds and closed signed volume."""
    shape = ifcopenshell.geom.create_shape(settings, shell)
    mesh = getattr(shape, "geometry", shape)
    axis_limits = tuple(zip(*bounds))
    expected_points = {(x, y, z) for x in axis_limits[0] for y in axis_limits[1] for z in axis_limits[2]}
    vertices = {tuple(round(value, 10) for value in mesh.verts[i:i+3]) for i in range(0, len(mesh.verts), 3)}
    volume = ifcopenshell.util.shape.get_volume(mesh)
    assert vertices == expected_points, (vertices, expected_points)
    assert math.isclose(volume, expected_volume, abs_tol=1e-8), volume
    return {"shell": shell.id(), "vertices": len(vertices), "triangles": len(mesh.faces) // 3, "volume": volume}


assert solid.is_a("IfcAdvancedBrepWithVoids") and len(solid.Voids) == 1
outer = shell_mesh(solid.Outer, vectors["outer"], vectors["outerVolume"])
inner = shell_mesh(solid.Voids[0], vectors["inner"], vectors["voidVolume"])
print(json.dumps({
    "ifc_schema": model.schema_identifier,
    "ifcopenshell": ifcopenshell.version,
    "express_violations": len(logger.statements),
    "express_rule": rule,
    "all_void_faces_advanced": True,
    "outer": outer,
    "void": inner,
    "source_volume": outer["volume"] - inner["volume"],
}))
