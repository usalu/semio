from pathlib import Path
import hashlib
import json
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "ground-space-finishes.vectors.json").read_text())
raw = Path(vectors["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == vectors["sourceSha256"]
house = json.loads(raw)
fields = (("floor_finish", "FloorCovering"), ("wall_finish", "WallCovering"), ("ceiling_finish", "CeilingCovering"))
name = "Pset_SpaceCoveringRequirements"

for cap in json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]:
    p = ticket / cap["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == cap["sha256"]
    graph = ifcopenshell.open(str(p))
    for case in vectors["spaces"]:
        row = house["spaces"][case["key"]]
        expected = []
        for field, column in fields:
            key = row.get(field)
            if key is not None:
                expected.append((column, house["materials"].get(key, {"name": key})["name"]))
        product = graph[case["product"]]
        assert product.ObjectType == case["key"]
        covers = [x for x in product.IsDefinedBy if x.is_a("IfcRelDefinesByProperties")
            and x.RelatingPropertyDefinition.Name == name]
        if not expected:
            assert not covers and case["relation"] is None
            continue
        cover, = covers
        props = cover.RelatingPropertyDefinition.HasProperties
        assert [(prop.Name, prop.NominalValue.wrappedValue) for prop in props] == expected
        assert all(prop.NominalValue.is_a("IfcLabel") for prop in props)
        assert [x.id() for x in cover.RelatedObjects] == [product.id()]
        assert cover.id() == case["relation"] and cover.GlobalId == case["guid"]
        assert cover.RelatingPropertyDefinition.id() == case["set"]
        assert [prop.id() for prop in props] == list(range(product.id() + 1, case["set"]))
    print(cap["path"], "matches source finish names and exact Hall/WC covering links")
