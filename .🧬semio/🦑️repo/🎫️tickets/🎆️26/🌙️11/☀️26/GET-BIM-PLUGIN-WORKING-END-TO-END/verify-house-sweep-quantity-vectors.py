"""Validate House sweep quantities and IFC swept profiles using IfcOpenShell."""
import json, math, sys
from pathlib import Path
import ifcopenshell
import ifcopenshell.util.element

ticket = Path(__file__).resolve().parent
data = json.loads((ticket / "house-sweep-quantity-vectors.json").read_text())
assert data["schema"] == "semio.house.sweep-quantity.v1" and len(data["runs"]) == 7
paths = [Path(p) for p in sys.argv[1:]] or [
    ticket / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",
    ticket / "🗑️generated/house-content-preview/ifc-flight-without-body.ifc",
]
def near(a, b):
    return math.isclose(float(a), float(b), rel_tol=0.0, abs_tol=1e-9)
for path in paths:
    f = ifcopenshell.open(str(path))
    for row in data["runs"]:
        member = f.by_id(row["product_id"])
        assert member.is_a("IfcMember") and member.Tag == row["sweep_key"]
        pset = ifcopenshell.util.element.get_psets(member)["Semio_WallSweep"]
        assert pset["SweepId"] == row["sweep_key"] and pset["Run"] == row["run"]
        assert row["run_key"] == row["sweep_key"] + (f":run{row['run']}" if row["run"] else "")
        solid = member.Representation.Representations[0].Items[0]
        assert solid.is_a("IfcExtrudedAreaSolid") and near(solid.Depth, row["length"])
        profile = solid.SweptArea.OuterCurve
        points = [tuple(p.Coordinates[:2]) for p in profile.Points]
        assert points[0] == points[-1]
        area = abs(sum(x1*y2-x2*y1 for (x1,y1),(x2,y2) in zip(points,points[1:]))) / 2
        assert near(area, row["area"]) and near(area * solid.Depth, row["volume"])
        relation = f.by_id(row["relation_id"])
        assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatedObjects[0].id() == member.id()
        assert relation.GlobalId == row["relation_guid"]
        q = relation.RelatingPropertyDefinition
        assert q.id() == row["set_id"] and q.GlobalId == row["set_guid"] and q.Name == "Qto_MemberBaseQuantities"
        assert [x.Name for x in q.Quantities] == ["Length", "CrossSectionArea", "GrossVolume"]
        assert all(near(x[3], value) for x, value in zip(q.Quantities, (row["length"],row["area"],row["volume"])))
    print(f"{path.name}: validated {len(data['runs'])} sweep profiles and quantity groups")
