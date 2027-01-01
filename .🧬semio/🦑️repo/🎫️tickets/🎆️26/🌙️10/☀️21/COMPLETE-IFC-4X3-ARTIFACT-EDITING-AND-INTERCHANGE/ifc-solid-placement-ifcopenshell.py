"""🔬 Checks the exported native placement and unchanged tunnel volume in IfcOpenShell."""
import json
import math
from pathlib import Path
import sys

packages, before, after = map(Path, sys.argv[1:4])
angle = float(sys.argv[4]) if len(sys.argv) > 4 else 0
sys.path.insert(0, str(packages.resolve()))

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

if ifcopenshell.version != "0.8.4":
    raise ValueError(f"Unqualified IfcOpenShell version {ifcopenshell.version}")
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
settings.set("convert-back-units", True)


def inspect(path):
    model = ifcopenshell.open(str(path))
    logger = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, logger, express_rules=True)
    product = model.by_id(1001)
    placement = product.ObjectPlacement.RelativePlacement.Location.Coordinates
    shape = ifcopenshell.geom.create_shape(settings, product)
    mesh = shape.geometry
    vertices = [tuple(mesh.verts[i:i+3]) for i in range(0, len(mesh.verts), 3)]
    triangles = [tuple(mesh.faces[i:i+3]) for i in range(0, len(mesh.faces), 3)]
    volume = 0.0
    for indices in triangles:
        (a, b, c), (d, e, f), (g, h, i) = [vertices[index] for index in indices]
        volume += (a*(e*i-f*h) + b*(f*g-d*i) + c*(d*h-e*g))/6
    assert model.schema_identifier == "IFC4X3_ADD2"
    assert not logger.statements, logger.statements
    assert math.isclose(abs(volume), 72, abs_tol=1e-8), volume
    assert len(vertices) == 16 and len(triangles) == 32
    return {"placement": placement, "vertices": sorted(vertices), "triangles": len(triangles), "volume": abs(volume)}


original, edited = inspect(before), inspect(after)
if angle:
    assert original["placement"] == edited["placement"] == (12.0, 0.0, 0.0)
    radians = math.radians(angle)
    c, s = math.cos(radians), math.sin(radians)
    expected = [(12+c*(x-12)-s*y, s*(x-12)+c*y, z) for x, y, z in original["vertices"]]
else:
    assert original["placement"] == (0.0, 0.0, 0.0)
    assert edited["placement"] == (12.0, 0.0, 0.0)
    expected = [(x+12, y, z) for x, y, z in original["vertices"]]
unmatched = list(edited["vertices"])
for wanted in expected:
    matches = [actual for actual in unmatched if all(math.isclose(a, b, abs_tol=1e-8) for a, b in zip(actual, wanted))]
    assert len(matches) == 1, (wanted, matches)
    unmatched.remove(matches[0])
assert not unmatched
print(json.dumps({"ifcopenshell": ifcopenshell.version, "express_violations": 0,
                  "vertices": len(expected), "triangles": edited["triangles"],
                  "volume_m3": edited["volume"], "translation_m": [0 if angle else 12, 0, 0],
                  "rotation_degrees": angle}))
