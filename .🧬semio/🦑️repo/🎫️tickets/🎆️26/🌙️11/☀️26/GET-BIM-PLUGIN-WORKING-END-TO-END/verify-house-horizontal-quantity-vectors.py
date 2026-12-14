"""Validate historical House slab and first-roof quantity vectors using IfcOpenShell."""
import json, math, sys
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).resolve().parent
data = json.loads((ticket / "house-horizontal-quantity-vectors.json").read_text())
assert data["schema"] == "semio.house.horizontal-quantity.v1" and len(data["groups"]) == 5
paths = [Path(p) for p in sys.argv[1:]] or [
    ticket / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",
    ticket / "🗑️generated/house-content-preview/ifc-flight-without-body.ifc",
]
def near(a, b):
    return math.isclose(float(a), float(b), rel_tol=0.0, abs_tol=1e-8)
for path in paths:
    f = ifcopenshell.open(str(path))
    for group in data["groups"]:
        obj = f.by_id(group["product_id"])
        assert obj.is_a().upper() == group["kind"] and obj.Tag == group["key"]
        rel = f.by_id(group["relation_id"])
        assert rel.is_a("IfcRelDefinesByProperties") and rel.GlobalId == group["relation_guid"]
        assert len(rel.RelatedObjects) == 1 and rel.RelatedObjects[0].id() == obj.id()
        q = rel.RelatingPropertyDefinition
        assert q.id() == group["set_id"] and q.GlobalId == group["set_guid"] and q.Name == group["set_name"]
        assert [x.Name for x in q.Quantities] == group["names"]
        assert [x.id() for x in q.Quantities] == group["quantity_ids"]
        assert all(near(x[3], y) for x,y in zip(q.Quantities, group["values"]))
        if obj.is_a("IfcSlab"):
            solid = obj.Representation.Representations[0].Items[0]
            assert solid.is_a("IfcExtrudedAreaSolid") and near(solid.Depth, group["values"][0])
            assert near(group["values"][4], group["values"][0]*group["values"][2])
            assert near(group["values"][5], group["values"][0]*group["values"][3])
            assert len(getattr(solid.SweptArea, "InnerCurves", None) or []) == group["holes"]
        else:
            assert obj.Representation is None
    print(f"{path.name}: validated four slab groups and first roof group")
