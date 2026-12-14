import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-ramp-parent.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def assert_storey(element):
    assert [r.RelatingStructure.Name for r in element.ContainedInStructure] == [expected["floor"]]

def quantity_values(element, name):
    group, = (r.RelatingPropertyDefinition for r in element.IsDefinedBy if r.RelatingPropertyDefinition.Name == name)
    return {q.Name: q[3] for q in group.Quantities}

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for row_id, tag, mesh_id, points, faces, length, height in expected["railings"]:
        rail = model.by_id(row_id)
        assert rail.is_a("IfcRailing") and rail.Tag == tag
        assert_storey(rail)
        representation, = rail.Representation.Representations
        mesh, = representation.Items
        assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == mesh_id
        assert len(mesh.Coordinates.CoordList) == points and len(mesh.CoordIndex) == faces
        assert all(len(set(face)) == 3 and all(1 <= i <= points for i in face) for face in mesh.CoordIndex)
        assert quantity_values(rail, "Qto_RailingBaseQuantities") == {"Length": length, "Height": height}
    wanted = expected["ramp"]
    ramp = model.by_id(wanted["id"])
    assert ramp.is_a("IfcRamp") and ramp.Tag == wanted["tag"]
    assert_storey(ramp)
    assert ramp.ObjectPlacement.id() == wanted["placement"]
    material, = (r.RelatingMaterial for r in ramp.HasAssociations if r.is_a("IfcRelAssociatesMaterial"))
    assert (material.id(), material.Name) == (wanted["material"], wanted["materialName"])
    assert quantity_values(ramp, "Qto_RampBaseQuantities") == wanted["quantities"]
    parts = [part for relation in ramp.IsDecomposedBy for part in relation.RelatedObjects]
    assert [part.id() for part in parts] == [row[0] for row in wanted["parts"]]
    for part, (_, kind, tag, mesh_id) in zip(parts, wanted["parts"]):
        assert part.is_a(kind) and part.Tag == tag
        representation, = part.Representation.Representations
        mesh, = representation.Items
        assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == mesh_id
        points = len(mesh.Coordinates.CoordList)
        assert points > 0 and len(mesh.CoordIndex) > 0
        assert all(len(set(face)) == 3 and all(1 <= i <= points for i in face) for face in mesh.CoordIndex)
print(f"Ramp material, five components, quantities and both hosted railings matched in {len(captures)} retained IFC captures")
