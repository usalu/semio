"""🏠 Verify the tray, Lighting system and first Space in retained Family House exports."""
import json
from pathlib import Path

import ifcopenshell
from ifcopenshell.util.element import get_type

ticket = Path(__file__).parent
wanted = json.loads((ticket / "editor-tray-first-space.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    tray = wanted["tray"]
    product = model.by_id(tray["row"])
    assert product.is_a("IfcCableCarrierSegment") and (product.Name, product.Tag) == (tray["name"], tray["tag"])
    kind = get_type(product)
    assert (kind.id(), kind.Name) == (tray["type"], tray["typeName"])
    containment, = product.ContainedInStructure
    assert containment.RelatingStructure.Name == tray["storey"]
    mesh, = (item for item in model.traverse(product.Representation) if item.is_a("IfcTriangulatedFaceSet"))
    assert mesh.id() == tray["mesh"]
    assert (len(mesh.Coordinates.CoordList), len(mesh.CoordIndex)) == (tray["points"], tray["triangles"])

    lighting = wanted["lighting"]
    system = model.by_id(lighting["system"])
    assert system.is_a("IfcDistributionSystem") and system.Name == "Lighting"
    assigned = model.by_id(lighting["assignment"])
    assert assigned.RelatingGroup == system and [item.id() for item in assigned.RelatedObjects] == lighting["items"]
    services = model.by_id(lighting["services"])
    assert services.RelatingSystem == system and all(building.is_a("IfcBuilding") for building in services.RelatedBuildings)
    assert services.RelatedBuildings

    first = wanted["space"]
    space = model.by_id(first["row"])
    assert space.is_a("IfcSpace") and (space.Name, space.LongName) == (first["name"], first["longName"])
    assert (space.ObjectPlacement.id(), space.Representation.id()) == (first["placement"], first["body"])
    solid, = (item for item in model.traverse(space.Representation) if item.is_a("IfcExtrudedAreaSolid"))
    assert (solid.id(), solid.SweptArea.id()) == (first["extrusion"], first["profile"])
print(f"Tray type, Lighting system membership and first Space matched in {len(captures)} retained IFC captures")
