import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-stair-railings.vectors.json").read_text())["rows"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for row_id, kind, tag, floor, parent, mesh_id, points, faces in expected:
        element = model.by_id(row_id)
        assert element.is_a(kind) and element.Tag == tag
        assert [r.RelatingStructure.Name for r in element.ContainedInStructure] == ([floor] if floor else [])
        assert [r.RelatingObject.id() for r in element.Decomposes] == ([parent] if parent else [])
        representation, = element.Representation.Representations
        mesh, = representation.Items
        assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == mesh_id
        assert len(mesh.Coordinates.CoordList) == points and len(mesh.CoordIndex) == faces
        assert all(len(set(face)) == 3 and all(1 <= i <= points for i in face) for face in mesh.CoordIndex)
print(f"Stair railings, panel and baluster placement, decomposition and mesh extents matched in {len(captures)} retained IFC captures")
