from pathlib import Path
import hashlib
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.unit

here=Path(__file__).parent
metres=ifcopenshell.open(str(here/"ifc-stepped-quarter-turn.ifc"))
millimetres=ifcopenshell.util.unit.convert_file_length_units(metres,"MILLIMETER")
flight=millimetres.by_guid("0000000000000000000501")
assert abs(flight.RiserHeight-150)<1e-8 and abs(flight.TreadLength-320)<1e-8
path=here/"ifc-stepped-quarter-turn-mm.ifc"
millimetres.write(str(path))
print("SHA256",hashlib.sha256(path.read_bytes()).hexdigest())
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS,True)
def points(part):
    shape=ifcopenshell.geom.create_shape(settings,part)
    return list(shape.geometry.verts)
for guid in ["0000000000000000000501","0000000000000000000502","0000000000000000000503"]:
    a=points(metres.by_guid(guid))
    b=points(millimetres.by_guid(guid))
    assert len(a)==len(b) and all(abs(x-y)<1e-8 for x,y in zip(a,b)),guid
print("IfcOpenShell: metre and millimetre flights and landing have identical SI geometry")
