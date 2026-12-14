"""Validate opening quantity vectors against retained IFC files with IfcOpenShell."""
import json
import math
import sys
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).resolve().parent
vectors = json.loads((ticket / "house-opening-quantity-vectors.json").read_text())
assert vectors["schema"] == "semio.house.opening-quantity.v1"
groups = vectors["groups"]
assert len(groups) == 34
assert sum(g["kind"] == "IFCDOOR" for g in groups) == 9
assert sum(g["kind"] == "IFCWINDOW" for g in groups) == 25
paths = [Path(p) for p in sys.argv[1:]] or [
    ticket / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",
    ticket / "🗑️generated/house-content-preview/ifc-flight-without-body.ifc",
]
def equal(a, b):
    return math.isclose(float(a), float(b), rel_tol=0.0, abs_tol=1e-9)
for path in paths:
    model = ifcopenshell.open(str(path))
    actual = [r for r in model.by_type("IfcRelDefinesByProperties")
              if r.RelatingPropertyDefinition.is_a("IfcElementQuantity")
              and r.RelatingPropertyDefinition.Name in ("Qto_DoorBaseQuantities", "Qto_WindowBaseQuantities")]
    assert len(actual) == len(groups), (path, len(actual))
    for group, relation in zip(groups, actual):
        product = model.by_id(group["product_id"])
        assert product.is_a().upper() == group["kind"]
        assert product.Tag == group["key"]
        assert equal(product.OverallHeight, group["height"])
        assert equal(product.OverallWidth, group["width"])
        assert equal(group["area"], group["height"] * group["width"])
        assert relation.id() == group["relation_id"]
        assert relation.GlobalId == group["relation_guid"]
        assert len(relation.RelatedObjects) == 1 and relation.RelatedObjects[0].id() == product.id()
        quantity_set = relation.RelatingPropertyDefinition
        assert quantity_set.id() == group["set_id"]
        assert quantity_set.GlobalId == group["set_guid"] and quantity_set.Name == group["set_name"]
        quantities = quantity_set.Quantities
        assert [q.id() for q in quantities] == group["quantity_ids"]
        assert [q.Name for q in quantities] == ["Height", "Width", "Area"]
        assert [q.is_a() for q in quantities] == ["IfcQuantityLength", "IfcQuantityLength", "IfcQuantityArea"]
        assert all(equal(q[3], value) for q, value in zip(quantities, (group["height"], group["width"], group["area"])))
    print(f"{path.name}: validated {len(actual)} opening quantity groups")
