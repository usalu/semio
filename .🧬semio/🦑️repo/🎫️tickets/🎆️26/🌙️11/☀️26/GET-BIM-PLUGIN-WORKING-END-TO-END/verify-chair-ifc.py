"""🪑️ Verify authored Chair occurrences, placement, type and overrides in IFC witnesses."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
source_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
source = json.loads(Path(source_path).read_text())
products = [2207, 2218, 2226, 2237]

def check(model):
    family = model.by_id(2199)
    assert family.is_a("IfcFurnitureType") and family.Tag == "fam-chair" and family.Name == source["families"]["fam-chair"]["name"]
    relation = model.by_id(4163)
    assert relation.is_a("IfcRelDefinesByType") and relation.RelatingType == family
    assert [chair.id() for chair in relation.RelatedObjects] == products
    for ordinal, product_id in enumerate(products, start=1):
        key = f"cmp-chair-{ordinal}"
        authored = source["components"][key]
        chair = model.by_id(product_id)
        assert chair.is_a("IfcFurniture") and chair.Tag == key and chair.Name == authored["name"]
        assert [link.id() for link in chair.IsTypedBy] == [4163]
        assert authored["storey"] == "st-ground" and chair.ObjectPlacement.PlacementRelTo.id() == 488
        coords = chair.ObjectPlacement.RelativePlacement.Location.Coordinates
        expected_coords = (authored["position"]["x"], authored["position"]["y"], authored["elevation"])
        assert all(abs(value - expected) < 1e-12 for value, expected in zip(coords, expected_coords))
        override_links = [link for link in chair.IsDefinedBy if link.RelatingPropertyDefinition.Name == "Semio_ComponentOverrides"]
        expected = {value["name"]: value["value"] for value in source["component_overrides"].values() if value["component"] == key}
        assert len(override_links) == bool(expected)
        if expected:
            link, = override_links
            assert link.id() == {1: 2210, 3: 2229}[ordinal]
            actual = {prop.Name: prop.NominalValue.wrappedValue for prop in link.RelatingPropertyDefinition.HasProperties}
            assert actual == expected

for capture in captures:
    witness = ticket / capture["path"]
    assert hashlib.sha256(witness.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(witness))
    check(model)
    link = model.by_id(2210)
    old = link.RelatedObjects
    link.RelatedObjects = (model.by_id(2218),)
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError("incorrect Chair override attachment was accepted")
    link.RelatedObjects = old
    print(capture["path"], "four Chair placements, one family, authored override presence and negative retarget passed")
