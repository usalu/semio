"""🌀️ Verify the first authored tray placement, axis and representation in both IFC captures."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
source_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
snapshot = json.loads(Path(source_path).read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
key = "mep-tray-living"
source = snapshot["mep_elements"][key]
endpoints = tuple((p["x"], p["y"], p["z"]) for p in source["path"])


def check(model):
    points, faces = model.by_id(2308), model.by_id(2309)
    body, polyline, axis, shape, placement, tray = (model.by_id(i) for i in range(2310, 2316))
    assert points.is_a("IfcCartesianPointList3D") and len(points.CoordList) == 8
    assert faces.is_a("IfcTriangulatedFaceSet") and faces.Coordinates == points and len(faces.CoordIndex) == 12
    assert body.is_a("IfcShapeRepresentation") and body.ContextOfItems.id() == 5
    assert body.RepresentationIdentifier == "Body" and body.RepresentationType == "Tessellation" and tuple(body.Items) == (faces,)
    assert polyline.is_a("IfcPolyline") and tuple(p.id() for p in polyline.Points) == (2263, 2271)
    assert tuple(tuple(p.Coordinates) for p in polyline.Points) == endpoints
    assert axis.is_a("IfcShapeRepresentation") and axis.ContextOfItems.id() == 6
    assert axis.RepresentationIdentifier == "Axis" and axis.RepresentationType == "Curve3D" and tuple(axis.Items) == (polyline,)
    assert shape.is_a("IfcProductDefinitionShape") and tuple(shape.Representations) == (axis, body)
    assert placement.is_a("IfcLocalPlacement") and placement.PlacementRelTo.id() == 488 and placement.RelativePlacement.id() == 2
    storey, = [s for s in model.by_type("IfcBuildingStorey") if s.ObjectPlacement == placement.PlacementRelTo]
    assert storey.Name == snapshot["storeys"][source["storey"]]["name"]
    assert tuple(placement.RelativePlacement.Location.Coordinates) == (0.0, 0.0, 0.0)
    assert tray.is_a("IfcCableCarrierSegment") and tray.Tag == key and tray.Name == source["name"]
    assert tray.Representation == shape and tray.ObjectPlacement == placement
    property_value, properties, tray_type = (model.by_id(i) for i in range(2316, 2319))
    assert property_value.is_a("IfcPropertySingleValue") and property_value.Name == "Shape"
    assert json.loads(property_value.NominalValue.wrappedValue) == source["shape"]
    assert properties.is_a("IfcPropertySet") and properties.Name == "Semio_Authoring" and tuple(properties.HasProperties) == (property_value,)
    assert tray_type.is_a("IfcCableCarrierSegmentType") and tray_type.PredefinedType == "CABLETRAYSEGMENT"
    assert tuple(tray_type.HasPropertySets) == (properties,)
    system, grouped, served = (model.by_id(i) for i in range(2319, 2322))
    assert system.is_a("IfcDistributionSystem") and system.Name == source["system"]
    assert grouped.RelatingGroup == system and tuple(item.id() for item in grouped.RelatedObjects) == (2315, 2266, 2274)
    assert served.RelatingSystem == system and tuple(item.id() for item in served.RelatedBuildings) == (479,)


def reject(model, entity, attr, wrong):
    prior = getattr(entity, attr)
    setattr(entity, attr, wrong)
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError(f"negative mutation {entity.id()}.{attr} accepted")
    finally:
        setattr(entity, attr, prior)


for capture in captures:
    file = ticket / capture["path"]
    assert hashlib.sha256(file.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(file))
    check(model)
    reject(model, model.by_id(2311), "Points", tuple(reversed(model.by_id(2311).Points)))
    reject(model, model.by_id(2313), "Representations", tuple(reversed(model.by_id(2313).Representations)))
    reject(model, model.by_id(2314), "RelativePlacement", model.by_id(951))
    reject(model, model.by_id(2320), "RelatedObjects", tuple(model.by_id(2320).RelatedObjects[1:]))
    check(model)
    print(capture["path"], "tray geometry links, authoring, lighting and four mutations passed")
