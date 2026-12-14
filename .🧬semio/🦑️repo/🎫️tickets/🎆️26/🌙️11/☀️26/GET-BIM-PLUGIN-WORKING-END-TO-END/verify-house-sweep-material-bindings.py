"""🧷 Verify the wall-sweep material group in the captured House IFC."""
from pathlib import Path
import ifcopenshell

capture = Path(__file__).parent / "🗑️generated/acceptance-1796802184244-64b136ad/previous-Family-House.ifc"
model = ifcopenshell.open(str(capture))
row = model.by_id(4175)
assert row.is_a("IfcRelAssociatesMaterial")
assert row.RelatingMaterial.is_a("IfcMaterial")
assert row.RelatingMaterial.id() == 234
expected = [1733,1752,1771,1790,1809,1828,1847,1977,1991,2100,2094]
assert [item.id() for item in row.RelatedObjects] == expected
assert all(item.is_a("IfcMember") and item.ObjectType == "WallSweep" for item in row.RelatedObjects[:7])
assert [item.Tag for item in row.RelatedObjects[:7]] == ["ws-cross-wall"]*4+["ws-living-south"]*3
print("PASS: seven wall sweep bindings precede roof and stair entries in #4175")
