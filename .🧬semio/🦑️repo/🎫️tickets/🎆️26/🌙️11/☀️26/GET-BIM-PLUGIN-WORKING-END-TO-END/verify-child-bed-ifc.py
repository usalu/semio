"""Verify the Child Bed IFC family, occurrence, and overrides with IfcOpenShell."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
manifest = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
source = Path(json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"])
model = json.loads(source.read_text())

def property_text(row):
    assert row.is_a("IfcPropertySingleValue")
    assert row.NominalValue.is_a("IfcLabel")
    return row.NominalValue.wrappedValue

def verify(ifc, overrides):
    family = model["components"]["cmp-bed-child"]["family"]
    furniture_type = ifc.by_id(2174)
    assert furniture_type.is_a("IfcFurnitureType")
    assert furniture_type.Tag == family
    authoring = ifc.by_id(2173)
    assert furniture_type.HasPropertySets == (authoring,)
    assert authoring.Name == "Semio_Authoring"
    assert [row.Name for row in authoring.HasProperties] == ["Family", "Parameters", "Solids"]
    assert json.loads(property_text(ifc.by_id(2170))) == model["families"][family]
    occurrence = ifc.by_id(2182)
    assert occurrence.is_a("IfcFurniture") and occurrence.Tag == "cmp-bed-child"
    assert occurrence.Name == model["components"]["cmp-bed-child"]["name"]
    assert occurrence.ObjectPlacement.id() == 2181
    assert occurrence.ObjectPlacement.PlacementRelTo.id() == 492
    assert len(ifc.by_id(2175).CoordList) == 22
    assert len(ifc.by_id(2176).CoordIndex) == 36
    assert ifc.by_id(2176).Coordinates.id() == 2175
    assert occurrence.Representation.Representations[0].Items == (ifc.by_id(2176),)
    group = ifc.by_id(2185)
    assert group.Name == "Semio_ComponentOverrides"
    assert [row.id() for row in group.HasProperties] == [2183, 2184]
    assert [(row.Name, property_text(row)) for row in group.HasProperties] == overrides
    relation = ifc.by_id(2186)
    assert relation.is_a("IfcRelDefinesByProperties")
    assert relation.RelatedObjects == (occurrence,) and relation.RelatingPropertyDefinition == group
    master = ifc.by_id(2194)
    assert master.is_a("IfcFurniture") and master.Tag == "cmp-bed-master"
    type_relation = ifc.by_id(4162)
    assert type_relation.is_a("IfcRelDefinesByType")
    assert type_relation.RelatingType == furniture_type
    assert type_relation.RelatedObjects == (occurrence, master)
    assert occurrence.IsTypedBy == (type_relation,) and master.IsTypedBy == (type_relation,)
    assert all(
        rel.RelatingPropertyDefinition.Name != "Semio_ComponentOverrides"
        for rel in master.IsDefinedBy if rel.is_a("IfcRelDefinesByProperties")
    )

overrides = sorted((row["name"], row["value"]) for row in model["component_overrides"].values() if row["component"] == "cmp-bed-child")
assert [name for name, _ in overrides] == ["length", "width"]
for capture in manifest["captures"]:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    ifc = ifcopenshell.open(path)
    verify(ifc, overrides)
    bad = [*overrides[:-1], ("width", "900 m")]
    try:
        verify(ifc, bad)
    except AssertionError:
        pass
    else:
        raise AssertionError("incorrect width override was accepted")
    print(f"{path.name}: Child Bed family, mesh, occurrence, overrides, and wrong-width negative passed")
