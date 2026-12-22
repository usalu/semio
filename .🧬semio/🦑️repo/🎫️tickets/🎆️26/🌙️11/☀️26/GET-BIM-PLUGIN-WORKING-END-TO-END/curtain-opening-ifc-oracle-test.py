import json
import sys
import ifcopenshell
import ifcopenshell.guid
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("curtain_oracle", sys.argv[1]).load_module()
with open(sys.argv[2], encoding="utf-8") as source:
    fixture = json.load(source)
for schema in ("IFC2X3", "IFC4"):
    model = ifcopenshell.file(schema=schema)
    wall = model.create_entity("IfcCurtainWall", GlobalId=ifcopenshell.guid.new(), Tag="cw-1")
    for key, row in fixture.items():
        opening = model.create_entity("IfcOpeningElement", GlobalId=ifcopenshell.guid.new(), Tag=key)
        model.create_entity("IfcRelVoidsElement", GlobalId=ifcopenshell.guid.new(), RelatingBuildingElement=wall, RelatedOpeningElement=opening)
        kind = next(iter(row["kind"]))
        if kind != "Void":
            fill = model.create_entity("Ifc" + kind, GlobalId=ifcopenshell.guid.new(), Tag=key)
            model.create_entity("IfcRelFillsElement", GlobalId=ifcopenshell.guid.new(), RelatingOpeningElement=opening, RelatedBuildingElement=fill)
    oracle.check(model, fixture)
    model.by_type("IfcRelVoidsElement")[0].RelatingBuildingElement = model.create_entity("IfcWall", GlobalId=ifcopenshell.guid.new())
    try:
        oracle.check(model, fixture)
    except AssertionError:
        pass
    else:
        raise AssertionError("wrong host was accepted")
print("IFC2X3 and IFC4 positive and wrong-host negative verified")
