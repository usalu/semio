from pathlib import Path
from importlib.metadata import version
import ifcopenshell
import ifcopenshell.geom

assert version("ifcopenshell") == "0.8.4.post1"
model = ifcopenshell.open(str(Path(__file__).with_name("ifc-horizontal-beam.ifc")))
beam = model.by_guid("0000000000000000000012")
assert beam.is_a("IfcBeam")
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
shape = ifcopenshell.geom.create_shape(settings, beam)
vertices = shape.geometry.verts
assert len(vertices) > 0
bounds = tuple(f(v) for v in (vertices[0::3], vertices[1::3], vertices[2::3]) for f in (min, max))
expected = (-3.5, -1.1, 1.525, 1.775, -0.5, 0.1)
assert all(abs(a - b) < 1e-8 for a, b in zip(bounds, expected)), (bounds, expected)
print("IFC beam world bounds", bounds)
