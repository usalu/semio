import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
wanted = json.loads((ticket / "editor-basin.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    expected = wanted["product"]
    basin = model.by_id(expected["id"])
    assert basin.is_a(expected["kind"]) and (basin.Name, basin.Tag) == (expected["name"], expected["tag"])
    containment, = basin.ContainedInStructure
    assert containment.RelatingStructure.Name == expected["storey"]

    expected = wanted["type"]
    relation, = basin.IsTypedBy
    family = relation.RelatingType
    assert family.is_a(expected["kind"]) and (family.id(), family.Name) == (expected["id"], expected["name"])
    labels = {p.id(): p for pset in family.HasPropertySets for p in pset.HasProperties}
    for row, name in wanted["labels"]:
        assert (labels[row].is_a(), labels[row].Name) == ("IfcPropertySingleValue", name)
    solids = labels[wanted["labels"][-1][0]].NominalValue.wrappedValue
    assert "m-ceramic" in solids

    expected = wanted["placement"]
    place = basin.ObjectPlacement
    assert (place.id(), place.PlacementRelTo.id()) == (expected["id"], expected["storey"])
    assert all(abs(actual - value) < 1e-12 for actual, value in zip(place.RelativePlacement.Location.Coordinates, expected["origin"], strict=True))

    expected = wanted["body"]
    body, = basin.Representation.Representations
    mesh, = body.Items
    assert basin.Representation.id() == expected["shape"] and body.id() == expected["representation"]
    assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == expected["mesh"]
    assert mesh.Coordinates.id() == expected["coordinates"]
    assert len(mesh.Coordinates.CoordList) == expected["points"] and len(mesh.CoordIndex) == expected["faces"]
    assert list(mesh.Coordinates.CoordList[0]) == expected["first"]
    assert list(mesh.CoordIndex[-1]) == expected["last"]

    qto, = (r.RelatingPropertyDefinition for r in basin.IsDefinedBy if r.RelatingPropertyDefinition.Name == "Qto_ComponentBaseQuantities")
    assert {q.Name: q[3] for q in qto.Quantities} == wanted["quantities"]
print(f"Basin placement, type, authoring, geometry and quantities matched in {len(captures)} retained IFC captures")
