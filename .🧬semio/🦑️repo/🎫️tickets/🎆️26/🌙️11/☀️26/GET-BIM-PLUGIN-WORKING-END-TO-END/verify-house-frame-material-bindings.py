"""🏛 Verify the authored column/beam material registration in the House capture."""
from pathlib import Path
import ifcopenshell

capture = Path(__file__).parent / "🗑️generated/acceptance-1796802184244-64b136ad/previous-Family-House.ifc"
model = ifcopenshell.open(str(capture))
relation = model.by_id(4173)
assert relation.is_a("IfcRelAssociatesMaterial")
assert relation.RelatingMaterial.id() == 210
assert relation.RelatingMaterial.is_a("IfcMaterial")
assert [x.id() for x in relation.RelatedObjects] == [343,350,1864,1872,2112,2106,2118,2124]
assert [x.is_a() for x in relation.RelatedObjects[:4]] == ["IfcColumnType","IfcBeamType","IfcColumn","IfcBeam"]
assert [x.Tag for x in relation.RelatedObjects[:4]] == ["ct-chs-168","bt-ipe-240","c-b-support","bm-b-support"]
print("PASS: frame type and occurrence material registrations precede the remaining steel cohort")
