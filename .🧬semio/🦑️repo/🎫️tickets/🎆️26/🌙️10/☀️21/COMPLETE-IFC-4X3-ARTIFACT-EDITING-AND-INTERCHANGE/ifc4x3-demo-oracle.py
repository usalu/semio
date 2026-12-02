"""🔬 Validate the owned IFC4x3 wall against IfcOpenShell's schema and geometry engine."""

import sys
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

model = ifcopenshell.open(str(Path(sys.argv[1])))
assert model.schema == "IFC4X3"
log = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, log)
assert not log.statements, log.statements
walls = model.by_type("IfcWall")
assert len(walls) == 1 and walls[0].Name == "Demo Wall"
shape = ifcopenshell.geom.create_shape(ifcopenshell.geom.settings(), walls[0])
vertices = shape.geometry.verts
assert len(vertices) == 24 and len(shape.geometry.faces) == 36
extents = [max(vertices[axis::3]) - min(vertices[axis::3]) for axis in range(3)]
assert all(abs(actual - expected) < 1e-9 for actual, expected in zip(extents, (4.0, 0.2, 3.0))), extents
print("IFC4X3 schema valid; wall mesh: 8 vertices, 12 triangles, 4 × 0.2 × 3 m")
