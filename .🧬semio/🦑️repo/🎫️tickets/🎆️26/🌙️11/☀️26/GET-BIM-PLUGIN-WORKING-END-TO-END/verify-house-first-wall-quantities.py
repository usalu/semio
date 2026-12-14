"""🧱 Verify the first wall's measured quantity rows in both IFC captures."""
from pathlib import Path
import math
import ifcopenshell

root = Path(__file__).parent / "🗑️generated"
captures = [root / "acceptance-1796802184244-64b136ad/previous-Family-House.ifc",
            root / "acceptance-1796803866284-2d4b3063/Family-House.ifc"]
expected = [
    ("IfcQuantityLength","Length",8.0),("IfcQuantityLength","Width",0.34),
    ("IfcQuantityLength","Height",6.451167051),("IfcQuantityArea","GrossFootprintArea",2.72),
    ("IfcQuantityArea","GrossSideArea",40.405186893),("IfcQuantityArea","NetSideArea",40.405186893),
    ("IfcQuantityVolume","GrossVolume",13.735469961),("IfcQuantityVolume","NetVolume",13.735469961),
]
signatures = []
for path in captures:
    model = ifcopenshell.open(str(path))
    for index,(kind,name,value) in enumerate(expected):
        row = model.by_id(4243+index)
        assert row.is_a() == kind and row.Name == name
        actual = getattr(row, {"IfcQuantityLength":"LengthValue","IfcQuantityArea":"AreaValue","IfcQuantityVolume":"VolumeValue"}[kind])
        assert math.isclose(actual,value,rel_tol=0,abs_tol=1e-12), (name,actual,value)
    quantity,relation=model.by_id(4251),model.by_id(4252)
    assert quantity.is_a("IfcElementQuantity") and quantity.Name=="Qto_WallBaseQuantities"
    assert [item.id() for item in quantity.Quantities] == list(range(4243,4251))
    assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatingPropertyDefinition.id()==4251
    assert [x.id() for x in relation.RelatedObjects]==[503] and relation.RelatedObjects[0].is_a("IfcWall")
    signatures.append((quantity.GlobalId,relation.GlobalId,relation.RelatedObjects[0].GlobalId))
    print(f"{path.name}: first wall quantities #4243–4252 verified")
assert signatures[0]==signatures[1]
print("PASS: both first-wall quantity records match")
