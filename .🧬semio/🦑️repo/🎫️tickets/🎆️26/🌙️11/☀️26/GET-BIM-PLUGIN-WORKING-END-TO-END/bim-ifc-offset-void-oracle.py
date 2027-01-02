from pathlib import Path
from importlib.metadata import version
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

assert version("ifcopenshell") == "0.8.4.post1"
model = ifcopenshell.open(str(Path(__file__).with_name("ifc-offset-void.ifc")))
logger = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, logger)
assert not logger.statements, logger.statements
opening = model.by_guid("0000000000000000000300")
assert opening.is_a("IfcOpeningElement")
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
shape = ifcopenshell.geom.create_shape(settings, opening)
vertices = shape.geometry.verts
assert vertices
bounds = tuple(f(v) for v in (vertices[0::3], vertices[1::3], vertices[2::3]) for f in (min, max))
expected = (-0.35, -0.15, -0.27, 0.23, 0.5, 1.5)
assert all(abs(a - b) < 1e-8 for a, b in zip(bounds, expected)), (bounds, expected)
print("IFC opening world bounds", bounds)
