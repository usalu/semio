"""🔍 Check material coverage and negative cases against an independent IFC parser."""
from pathlib import Path
import ifcopenshell

capture = Path(__file__).parent / "🗑️generated/acceptance-1796802184244-64b136ad/previous-Family-House.ifc"
model = ifcopenshell.open(str(capture))

def selected(item):
    entity = item.is_a()
    if entity in {"IfcWall","IfcCovering","IfcColumn","IfcBeam","IfcRamp","IfcRailing"}:
        return True
    if entity == "IfcSlab":
        return item.PredefinedType == "FLOOR"
    return entity == "IfcMember" and item.ObjectType == "WallSweep"

contained = [item.id() for row in model.by_type("IfcRelContainedInSpatialStructure") for item in row.RelatedElements if selected(item)]
related = [item.id() for row in model.by_type("IfcRelAssociatesMaterial") for item in row.RelatedObjects if selected(item)]

def covered(occurrences, bindings):
    return all(bindings.count(x) == 1 for x in occurrences) and all(occurrences.count(x) == 1 for x in bindings)

assert len(contained) == 52 and len(related) == 52
assert covered(contained, related)
assert not covered(contained, related[1:])
assert not covered(contained, related + [related[0]])
assert not covered(contained, related + [999999])
print("PASS: 52 selected contained products each have one material binding; missing, duplicate and extra rejected")
