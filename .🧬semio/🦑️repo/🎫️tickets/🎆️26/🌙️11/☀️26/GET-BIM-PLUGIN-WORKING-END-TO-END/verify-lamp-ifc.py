"""💡️ Verify the two authored Lamp occurrences and their type and override receipts."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
source = json.loads(Path(json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]).read_text())
products = [2266, 2274]

def check(model):
    family = model.by_id(2258)
    link = model.by_id(4165)
    assert family.is_a("IfcLightFixtureType") and family.Tag == "fam-lamp"
    assert family.Name == source["families"]["fam-lamp"]["name"]
    assert link.is_a("IfcRelDefinesByType") and link.RelatingType == family
    assert [product.id() for product in link.RelatedObjects] == products
    for ordinal, product_id in enumerate(products, start=1):
        key = f"cmp-lamp-{ordinal}"
        component = source["components"][key]
        product = model.by_id(product_id)
        assert product.is_a("IfcLightFixture") and product.Tag == key and product.Name == component["name"]
        assert [relation.id() for relation in product.IsTypedBy] == [4165]
        placement = product.ObjectPlacement
        axis = placement.RelativePlacement
        expected = (component["position"]["x"], component["position"]["y"], component["elevation"])
        assert tuple(axis.Location.Coordinates) == expected
        assert placement.PlacementRelTo.id() == 488 and component["storey"] == "st-ground"
        assert axis.Axis.id() == 522 and axis.RefDirection.id() == 973
        overrides = [entry for entry in product.IsDefinedBy if entry.RelatingPropertyDefinition.Name == "Semio_ComponentOverrides"]
        expected = {value["name"]: value["value"] for value in source["component_overrides"].values() if value["component"] == key}
        assert len(overrides) == bool(expected)
        if expected:
            relation, = overrides
            assert relation.id() == 2277
            issued = {prop.Name: prop.NominalValue.wrappedValue for prop in relation.RelatingPropertyDefinition.HasProperties}
            assert issued == expected

for capture in captures:
    witness = ticket / capture["path"]
    assert hashlib.sha256(witness.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(witness))
    check(model)
    link = model.by_id(2277)
    old = link.RelatedObjects
    link.RelatedObjects = (model.by_id(2266),)
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError("incorrect Lamp override attachment was accepted")
    link.RelatedObjects = old
    print(capture["path"], "lamp placements, shared type, drop override and wrong-target refusal verified")
