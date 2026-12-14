import json
from collections import Counter
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-roof-and-ceilings.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
def closed_mesh(mesh):
    edges = Counter(tuple(sorted((face[i], face[(i + 1) % 3]))) for face in mesh.CoordIndex for i in range(3))
    return bool(edges) and set(edges.values()) == {2}

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    bay = expected["bay"]
    roof = model.by_id(bay["roof"])
    assert roof.is_a("IfcRoof") and roof.Tag == bay["tag"] and roof.ObjectPlacement.id() == bay["placement"]
    mesh = model.by_id(bay["mesh"])
    assert mesh.is_a("IfcTriangulatedFaceSet") and closed_mesh(mesh)
    assert len(mesh.CoordIndex) == bay["faces"]
    outline = {}
    for x, y, z in mesh.Coordinates.CoordList:
        outline.setdefault(z, set()).add((x, y))
    assert sorted(outline) == bay["planes"]
    assert outline[bay["planes"][0]] == outline[bay["planes"][1]]
    assert len(outline[bay["planes"][0]]) == bay["outline_points"]
    for roof_id, tag, expected_layers in expected["roof_layers"]:
        roof = model.by_id(roof_id)
        assert roof.is_a("IfcRoof") and roof.Tag == tag
        assert [r.RelatingStructure.Name for r in roof.ContainedInStructure] == ["Attic"]
        layers = [layer for relation in roof.IsDecomposedBy for layer in relation.RelatedObjects]
        assert [layer.id() for layer in layers] == [row[0] for row in expected_layers]
        for ordinal, (layer, (_, mesh_id, points, faces)) in enumerate(zip(layers, expected_layers)):
            assert layer.is_a("IfcSlab") and layer.PredefinedType == "ROOF"
            assert layer.Tag == f"{tag}:layer{ordinal}"
            representation, = layer.Representation.Representations
            mesh, = representation.Items
            assert mesh.is_a("IfcTriangulatedFaceSet") and mesh.id() == mesh_id
            assert len(mesh.Coordinates.CoordList) == points and len(mesh.CoordIndex) == faces and closed_mesh(mesh)
    for product_id, usage_id, tag, floor, geometry, width, area in expected["ceilings"]:
        element = model.by_id(product_id)
        assert element.is_a("IfcCovering") and element.PredefinedType == "CEILING" and element.Tag == tag
        assert [row.RelatingStructure.Name for row in element.ContainedInStructure] == [floor]
        representation, = element.Representation.Representations
        body, = representation.Items
        assert body.is_a() == geometry
        if geometry == "IfcExtrudedAreaSolid":
            assert body.Depth == width
        else:
            assert closed_mesh(body) and len(body.Coordinates.CoordList) == 8 and len(body.CoordIndex) == 12
        usage, = (r.RelatingMaterial for r in element.HasAssociations if r.is_a("IfcRelAssociatesMaterial"))
        assert usage.id() == usage_id and usage.OffsetFromReferenceLine == width
        quantities, = (r.RelatingPropertyDefinition for r in element.IsDefinedBy if r.RelatingPropertyDefinition.is_a("IfcElementQuantity"))
        assert {q.Name: q[3] for q in quantities.Quantities} == {"Width": width, "GrossArea": area, "NetArea": area}
print(f"All eight roof-layer meshes and four ceiling bodies, materials and quantities matched in {len(captures)} retained IFC captures")
