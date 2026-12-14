import collections
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
for capture in vectors["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    products = sorted({item.id(): item for relation in model.by_type("IfcRelContainedInSpatialStructure") for item in relation.RelatedElements}.values(), key=lambda item: item.id())
    families = collections.Counter(item.is_a() for item in products)
    supported = {"IfcAnnotation", "IfcBeam", "IfcBuildingElementProxy", "IfcCableCarrierSegment", "IfcColumn", "IfcCovering", "IfcDoor", "IfcFurniture", "IfcGrid", "IfcLightFixture", "IfcMember", "IfcRailing", "IfcRamp", "IfcRoof", "IfcSanitaryTerminal", "IfcSlab", "IfcStair", "IfcWall", "IfcWindow"}
    unsupported = [item for item in products if item.is_a() not in supported]
    assert not unsupported
    spatial = {kind: [item.id() for item in model.by_type(kind)] for kind in ("IfcProject", "IfcSite", "IfcBuilding", "IfcBuildingStorey")}
    assert [len(spatial[kind]) for kind in spatial] == [1, 1, 1, 4]
    print("spatial", spatial)
    zones = model.by_type("IfcZone")
    assert [zone.id() for zone in zones] == [3356, 3361, 3366]
    print("zones", [(zone.id(), zone.Name) for zone in zones])
    areas = [item for item in model.by_type("IfcGroup") if item.is_a() == "IfcGroup" and item.ObjectType == "AreaScheme"]
    assert [area.id() for area in areas] == [3371, 3372, 3373, 3374]
    print("areas", [(area.id(), area.Name) for area in areas])
    type_names = ("IfcCoveringType", "IfcDoorType", "IfcRoofType", "IfcSlabType", "IfcWallType", "IfcWindowType", "IfcColumnType", "IfcBeamType")
    types = {kind: [(item.id(), item.Tag) for item in model.by_type(kind)] for kind in type_names}
    print("types", types)
    spaces = model.by_type("IfcSpace")
    assert len(spaces) == 12
    print("spaces", [(space.id(), space.Name) for space in spaces])
    print(capture["sha256"], "contained", len(products), "families", dict(sorted(families.items())), "first unsupported", (unsupported[0].id(), unsupported[0].is_a()) if unsupported else None)
