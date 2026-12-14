"""🧱 Verify the first three ordered House wall quantity sets in both captures."""
from pathlib import Path
import math
import ifcopenshell

root = Path(__file__).parent / "🗑️generated"
captures = [root / "acceptance-1796802184244-64b136ad/previous-Family-House.ifc",
            root / "acceptance-1796803866284-2d4b3063/Family-House.ifc"]
names = ["Length","Width","Height","GrossFootprintArea","GrossSideArea","NetSideArea","GrossVolume","NetVolume"]
classes = ["IfcQuantityLength"]*3+["IfcQuantityArea"]*3+["IfcQuantityVolume"]*2
values = [[8.0,0.34,6.451167051,2.72,40.405186893,40.405186893,13.735469961,13.735469961],
          [10.0,0.34,3.650129672,3.4,36.501296723,36.501296723,12.410440886,12.410440886],
          [10.0,0.34,3.650129672,3.4,36.501296723,36.501296723,12.410440886,12.410440886]]
products = [503,529,553]
signatures = []
for path in captures:
    model = ifcopenshell.open(str(path))
    snapshot = []
    for wall,product in enumerate(products):
        start=4243+10*wall
        for index,(kind,name,value) in enumerate(zip(classes,names,values[wall])):
            row=model.by_id(start+index)
            assert row.is_a()==kind and row.Name==name
            field={"IfcQuantityLength":"LengthValue","IfcQuantityArea":"AreaValue","IfcQuantityVolume":"VolumeValue"}[kind]
            assert math.isclose(getattr(row,field),value,rel_tol=0,abs_tol=1e-12)
        quantity,relation=model.by_id(start+8),model.by_id(start+9)
        assert quantity.is_a("IfcElementQuantity") and quantity.Name=="Qto_WallBaseQuantities"
        assert [x.id() for x in quantity.Quantities]==list(range(start,start+8))
        assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatingPropertyDefinition.id()==start+8
        assert [x.id() for x in relation.RelatedObjects]==[product]
        snapshot.append((quantity.GlobalId,relation.GlobalId,relation.RelatedObjects[0].GlobalId))
    signatures.append(snapshot)
    print(f"{path.name}: first three wall quantity groups #4243–4272 verified")
assert signatures[0]==signatures[1]
print("PASS: ordered first three wall quantity groups match")
