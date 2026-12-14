"""🏠 Verify the source Roof Space identity and typed IFC geometry relations."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
vector = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())
source = json.loads(Path(vector["source"]).read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
key = "sp-a1"
authored = source["spaces"][key]
own = source["storeys"][authored["storey"]]
floor = sum(row["height"] for row in source["storeys"].values()
            if row["building"] == own["building"] and 0 <= row["level"] < own["level"])


def check(model):
    placement, ring, profile, solid, body, shape, space = (model.by_id(i) for i in range(2322, 2329))
    assert space.is_a("IfcSpace") and space.Name == authored["number"] and space.LongName == authored["name"]
    assert space.Description == authored["usage"] and space.ObjectType == key
    assert space.PredefinedType == "INTERNAL" and space.ElevationWithFlooring == floor
    assert space.ObjectPlacement == placement and space.Representation == shape
    storey, = [row for row in model.by_type("IfcBuildingStorey") if row.ObjectPlacement == placement.PlacementRelTo]
    assert storey.Name == own["name"] and placement.RelativePlacement.id() == 2
    assert ring.is_a("IfcPolyline") and tuple(p.id() for p in ring.Points) == (517, 544, 543, 518, 517)
    assert profile.is_a("IfcArbitraryClosedProfileDef") and profile.OuterCurve == ring
    assert solid.is_a("IfcExtrudedAreaSolid") and solid.SweptArea == profile and solid.Position.id() == 2
    assert solid.Depth == own["height"] and tuple(solid.ExtrudedDirection.DirectionRatios) == (0.0, 0.0, 1.0)
    assert body.RepresentationIdentifier == "Body" and body.RepresentationType == "SweptSolid"
    assert tuple(body.Items) == (solid,) and tuple(shape.Representations) == (body,)


def reject(model, entity, field, wrong):
    prior = getattr(entity, field)
    setattr(entity, field, wrong)
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError(f"mutation for {entity.id()}.{field} was accepted")
    finally:
        setattr(entity, field, prior)


for capture in captures:
    file = ticket / capture["path"]
    assert hashlib.sha256(file.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(file))
    check(model)
    reject(model, model.by_id(2322), "PlacementRelTo", model.by_id(486))
    reject(model, model.by_id(2325), "Depth", 2.3)
    reject(model, model.by_id(2328), "ObjectType", "sp-b1")
    print(capture["path"], "Roof Space and three mutations passed")
