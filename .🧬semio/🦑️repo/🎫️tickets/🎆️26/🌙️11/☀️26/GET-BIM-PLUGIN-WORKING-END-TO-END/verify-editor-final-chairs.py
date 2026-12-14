"""🪑 Verify the last two Dining Chairs in the retained Family House exports."""
import json
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
from ifcopenshell.util.element import get_type

ticket = Path(__file__).parent
wanted = json.loads((ticket / "editor-final-chairs.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
settings = ifcopenshell.geom.settings()

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    chairs = []
    for row, name in wanted["products"]:
        chair = model.by_id(row)
        chairs.append(chair)
        assert chair.is_a("IfcFurniture") and chair.Name == name
        assert get_type(chair).id() == wanted["typeId"]
        representation, = chair.Representation.Representations
        mesh, = representation.Items
        assert mesh.is_a("IfcTriangulatedFaceSet")
        assert [len(mesh.Coordinates.CoordList), len(mesh.CoordIndex)] == wanted["meshSize"]
        owner = ifcopenshell.geom.create_shape(settings, chair)
        assert [len(owner.geometry.verts) // 3, len(owner.geometry.faces) // 3] == wanted["meshSize"]
    overrides = model.by_id(wanted["overrideRelation"])
    assert overrides.is_a("IfcRelDefinesByProperties") and list(overrides.RelatedObjects) == chairs[:1]
    assert overrides.RelatingPropertyDefinition.Name == "Semio_ComponentOverrides"
    assert all(r.RelatingPropertyDefinition.Name != "Semio_ComponentOverrides" for r in chairs[1].IsDefinedBy)
print(f"Final Dining Chairs, rendered mesh sizes and override provenance matched in {len(captures)} retained IFC captures")
