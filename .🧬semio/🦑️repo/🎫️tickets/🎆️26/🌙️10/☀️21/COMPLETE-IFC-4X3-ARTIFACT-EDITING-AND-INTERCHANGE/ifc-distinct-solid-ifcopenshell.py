"""🔬 Confirms the independently authored IFC solids and their volume in IfcOpenShell."""
import json
import math
from pathlib import Path
import sys

fixture, packages, cases = map(Path, sys.argv[1:])
sys.path.insert(0, str(packages.resolve()))

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

if ifcopenshell.version != "0.8.4":
    raise ValueError(f"Unqualified IfcOpenShell version {ifcopenshell.version}")
model = ifcopenshell.open(str(fixture))
logger = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, logger, express_rules=True)
settings = ifcopenshell.geom.settings()
settings.set("convert-back-units", True)
vectors = json.loads(cases.read_text())


def volume(mesh):
    vertices = [tuple(mesh.verts[i:i+3]) for i in range(0, len(mesh.verts), 3)]
    result = 0
    for i in range(0, len(mesh.faces), 3):
        (a, b, c), (d, e, f), (g, h, k) = (vertices[index] for index in mesh.faces[i:i+3])
        result += (a*(e*k-f*h) + b*(f*g-d*k) + c*(d*h-e*g))/6
    return result


solids = [model.by_id(identifier) for identifier in vectors["items"]]
values = [volume(ifcopenshell.geom.create_shape(settings, solid)) for solid in solids]
print(json.dumps({
    "ifc_schema": model.schema_identifier,
    "ifcopenshell": ifcopenshell.version,
    "express_violations": len(logger.statements),
    "source_volume": values,
    "items": [solid.id() for solid in solids],
    "shells": [solid.Outer.id() for solid in solids],
}))
if logger.statements:
    print(json.dumps(logger.statements, default=str)[:8000])
if logger.statements or len({solid.Outer.id() for solid in solids}) != len(solids):
    sys.exit(1)
if not all(math.isclose(value, 32, rel_tol=0, abs_tol=1e-8) for value in values):
    sys.exit(1)
