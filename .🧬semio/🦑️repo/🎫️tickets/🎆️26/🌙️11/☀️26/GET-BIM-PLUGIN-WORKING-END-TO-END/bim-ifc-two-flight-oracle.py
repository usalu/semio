import hashlib
from pathlib import Path
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate

path = Path(__file__).with_name("ifc-two-flight-stair.ifc")
assert hashlib.sha256(path.read_bytes()).hexdigest() == "e9eeca7ac276ebf5f9f4167c95a956290da211fc57ed9306cece7b546a467144"
model = ifcopenshell.open(str(path))
log = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, log)
assert not log.statements, log.statements
stair = model.by_guid("0000000000000000000400")
assert stair.PredefinedType == "QUARTER_TURN_STAIR"
flights = stair.IsDecomposedBy[0].RelatedObjects
assert len(flights) == 2
settings = ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS, True)
boxes = []
for flight in flights:
    shape = ifcopenshell.geom.create_shape(settings, flight)
    verts = shape.geometry.verts
    coords = list(zip(verts[::3], verts[1::3], verts[2::3]))
    boxes.append(tuple((min(p[i] for p in coords), max(p[i] for p in coords)) for i in range(3)))
expected = [((-0.75,0.75),(-0.5,0.5),(0.,0.2)),((1.5,2.5),(0.25,1.75),(1.5,1.7))]
for got,want in zip(boxes,expected):
    for (a,b),(c,d) in zip(got,want):
        assert abs(a-c)<1e-8 and abs(b-d)<1e-8, (boxes,expected)
print("IFC4 valid; flight world boxes:",boxes)
