import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-stair-section.vectors.json").read_text())["stairs"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def assert_mesh(element, points, faces):
    representation, = element.Representation.Representations
    mesh, = representation.Items
    assert mesh.is_a("IfcTriangulatedFaceSet")
    assert len(mesh.Coordinates.CoordList) == points and len(mesh.CoordIndex) == faces
    assert all(len(set(face)) == 3 and all(1 <= i <= points for i in face) for face in mesh.CoordIndex)

for capture in captures:
    path = ticket / capture["path"]
    model = ifcopenshell.open(str(path))
    for wanted in expected:
        parent = model.by_id(wanted["parent"])
        assert parent.is_a("IfcStair") and parent.Tag == wanted["tag"]
        assert [row.RelatingStructure.Name for row in parent.ContainedInStructure] == [wanted["storey"]]
        for ordinal, (entity_id, risers, treads, length, points, faces) in enumerate(wanted["flights"]):
            flight = model.by_id(entity_id)
            assert flight.is_a("IfcStairFlight") and flight.Tag == f'{wanted["tag"]}:flight{ordinal}'
            assert [r.RelatingObject for r in flight.Decomposes] == [parent]
            assert (flight.NumberOfRisers, flight.NumberOfTreads) == (risers, treads)
            if path.name == "ifc-flight-without-body.ifc" and flight.Tag == "sr-main:flight0":
                assert flight.Representation is None
            else:
                assert_mesh(flight, points, faces)
            quantities, = (r.RelatingPropertyDefinition for r in flight.IsDefinedBy if r.RelatingPropertyDefinition.Name == "Qto_StairFlightBaseQuantities")
            assert {q.Name: q[3] for q in quantities.Quantities} == {"Length": length, "Width": 0.9}
        entity_id, points, faces = wanted["stringer"]
        stringer = model.by_id(entity_id)
        assert stringer.is_a("IfcMember") and stringer.Tag == f'{wanted["tag"]}:stringer'
        assert [r.RelatingObject for r in stringer.Decomposes] == [parent]
        assert_mesh(stringer, points, faces)
print(f"Stair decompositions, flight quantities and stringer meshes matched in {len(captures)} captures, with the deliberate missing Main flight body detected")
