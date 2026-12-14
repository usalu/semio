"""📏 Verify the first deferred quantity records in both House IFC captures."""
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent / "🗑️generated"
captures = [root / "acceptance-1796802184244-64b136ad/previous-Family-House.ifc",
            root / "acceptance-1796803866284-2d4b3063/Family-House.ifc"]
expected = [(483,2.4),(487,2.6),(489,2.8),(493,2.7)]
signature = None
for path in captures:
    model = ifcopenshell.open(str(path))
    found = []
    for index,(storey,height) in enumerate(expected):
        start = 4227 + 4*index
        gross,net,quantity,relation = [model.by_id(i) for i in range(start,start+4)]
        assert gross.is_a("IfcQuantityLength") and gross.Name == "GrossHeight" and gross.LengthValue == height
        assert net.is_a("IfcQuantityLength") and net.Name == "NetHeight" and net.LengthValue == height
        assert quantity.is_a("IfcElementQuantity") and quantity.Name == "Qto_BuildingStoreyBaseQuantities"
        assert [x.id() for x in quantity.Quantities] == [start,start+1]
        assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatingPropertyDefinition.id() == start+2
        assert [x.id() for x in relation.RelatedObjects] == [storey]
        assert relation.RelatedObjects[0].is_a("IfcBuildingStorey")
        found.append((gross.LengthValue,quantity.GlobalId,relation.GlobalId,relation.RelatedObjects[0].GlobalId))
    if signature is None:
        signature = found
    assert found == signature
    print(f"{path.name}: storey quantity rows #4227–4242 verified")
print("PASS: both captures share the four ordered source storey quantities")
