"""🌙 Verify the uncut Basement Bay wall quantity rows in both IFC captures."""
from pathlib import Path
import math
import ifcopenshell

root = Path(__file__).parent / "🗑️generated"
captures = [root / "acceptance-1796802184244-64b136ad/previous-Family-House.ifc",
            root / "acceptance-1796803866284-2d4b3063/Family-House.ifc"]
names = ["Length","Width","Height","GrossFootprintArea","GrossSideArea","NetSideArea","GrossVolume","NetVolume"]
classes = ["IfcQuantityLength"]*3+["IfcQuantityArea"]*3+["IfcQuantityVolume"]*2
values = [3.477357068,0.37,2.6,1.284784468,9.041128376,9.041128376,3.340439617,3.340439617]
signatures = []
for path in captures:
    model = ifcopenshell.open(str(path))
    wall=model.by_id(611)
    assert wall.is_a("IfcWall") and wall.Tag=="w-b-bay" and not wall.HasOpenings
    for i,(kind,name,value) in enumerate(zip(classes,names,values)):
        row=model.by_id(4283+i)
        assert row.is_a()==kind and row.Name==name
        field={"IfcQuantityLength":"LengthValue","IfcQuantityArea":"AreaValue","IfcQuantityVolume":"VolumeValue"}[kind]
        assert math.isclose(getattr(row,field),value,rel_tol=0,abs_tol=1e-12)
    quantity,relation=model.by_id(4291),model.by_id(4292)
    assert quantity.is_a("IfcElementQuantity") and quantity.Name=="Qto_WallBaseQuantities"
    assert [x.id() for x in quantity.Quantities]==list(range(4283,4291))
    assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatingPropertyDefinition.id()==4291
    assert [x.id() for x in relation.RelatedObjects]==[611]
    signatures.append((quantity.GlobalId,relation.GlobalId,wall.GlobalId))
    print(f"{path.name}: curved wall quantity group #4283–4292 verified")
assert signatures[0]==signatures[1]
print("PASS: both uncut curved wall quantity records match")
