from pathlib import Path
import hashlib
import json
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())
raw = Path(vectors["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == vectors["sourceSha256"]
source = json.loads(raw)
key = min(source["wall_types"])
layers = source["wall_types"][key]["layers"]
functions = ",".join(layer["function"] for layer in layers)
assert functions == vectors["nextIfc2x3"]["value"]

for cap in json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]:
    p = ticket / cap["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == cap["sha256"]
    graph = ifcopenshell.open(str(p))
    assert len(graph.by_type("IfcZone")) == len(vectors["zones"])
    for case in vectors["zones"]:
        key = case["key"]
        zone = graph[case["product"]]
        props = graph[case["common"]]
        reference, = props.HasProperties
        link = graph[case["commonRelation"]]
        members = graph[case["membership"]]
        assert [zone.Name,zone.ObjectType] == [source["zones"][key]["name"],source["zones"][key]["category"]]
        assert props.Name == "Pset_ZoneCommon"
        assert reference.Name == "Reference"
        assert reference.NominalValue.is_a("IfcIdentifier") and reference.NominalValue.wrappedValue == key
        assert [x.id() for x in link.RelatedObjects] == [zone.id()]
        assert link.RelatingPropertyDefinition.id() == props.id()
        expected = [space for space in sorted(source["spaces"]) if source["spaces"][space].get("zone") == key]
        assert members.RelatingGroup.id() == zone.id()
        assert [p.ObjectType for p in members.RelatedObjects] == expected
        assert members.id() == case["membership"]
    wall = graph[vectors["ifc4WallProperty"]]
    assert wall.Name == "LayerFunctions" and wall.NominalValue.wrappedValue == functions
    print(cap["path"], "three exact zone memberships and first authored wall type property match")

probe = ifcopenshell.file(schema="IFC2X3")
probe.create_entity("IfcPropertySingleValue", "LayerFunctions",None,probe.create_entity("IfcLabel",functions),None)
property_row, = ifcopenshell.file.from_string(probe.to_string()).by_type("IfcPropertySingleValue")
assert property_row.NominalValue.is_a("IfcLabel") and property_row.NominalValue.wrappedValue == functions
print("independent IFC2X3 property round-trips the first wall's authored layer function list")
