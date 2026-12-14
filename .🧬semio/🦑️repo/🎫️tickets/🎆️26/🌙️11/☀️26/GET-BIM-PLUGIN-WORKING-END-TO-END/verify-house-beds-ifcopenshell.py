#!/usr/bin/env python3
"""🛏 Independently check the two retained House bed occurrences."""
import json, math
from pathlib import Path
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.element as element
import ifcopenshell.util.shape as shape

root = Path(__file__).resolve().parent
captures = [
    root / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",
    root / "🗑️generated/house-content-preview/ifc-flight-without-body.ifc",
]
settings = ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS, False)
rows = []
for path in captures:
    model = ifcopenshell.open(str(path))
    found = []
    for row_id, name in [(2182, "Child Bed"), (2194, "Master Bed")]:
        product = model.by_id(row_id)
        assert product.is_a("IfcFurniture") and product.Name == name
        family = element.get_type(product)
        assert family and family.id() == 2174 and family.Name == "Bed"
        sets = [x for x in model.traverse(product.Representation) if x.is_a("IfcTriangulatedFaceSet")]
        assert len(sets) == 1
        mesh = sets[0]
        assert (len(mesh.Coordinates.CoordList),len(mesh.CoordIndex)) == (22,36)
        coords = mesh.Coordinates.CoordList
        raw_bounds = [min(float(p[k]) for p in coords) for k in range(3)] + [max(float(p[k]) for p in coords) for k in range(3)]
        shape_owner = ifcopenshell.geom.create_shape(settings, product)
        geom = shape_owner.geometry
        verts = shape.get_vertices(geom)
        faces = shape.get_faces(geom)
        bounds = ([float(verts[:, axis].min()) for axis in range(3)] + [float(verts[:, axis].max()) for axis in range(3)]) if len(verts) else None
        found.append({"row": row_id, "name": name, "type_row": family.id(), "type_name": family.Name,
                      "mesh_row": mesh.id(), "raw_vertices": len(coords), "raw_triangles": len(mesh.CoordIndex), "raw_bounds": raw_bounds,
                      "vertices": len(verts), "triangles": len(faces), "bounds": bounds,
                      "volume": float(shape.get_volume(geom)) if len(verts) else None,
                      "has_material_association": element.get_material(product, should_inherit=True) is not None})
    rows.append(found)
for left, right in zip(*rows):
    for key in ["row", "name", "type_row", "type_name", "mesh_row", "raw_vertices", "raw_triangles", "has_material_association"]:
        assert left[key] == right[key], (key, left, right)
    assert all(math.isclose(a,b,abs_tol=1e-8,rel_tol=1e-8) for a,b in zip(left["raw_bounds"],right["raw_bounds"]))
    if left["bounds"] is not None and right["bounds"] is not None:
        assert left["vertices"] == right["vertices"] and left["triangles"] == right["triangles"]
        assert all(math.isclose(a,b,abs_tol=1e-8,rel_tol=1e-8) for a,b in zip(left["bounds"],right["bounds"]))
        assert math.isclose(left["volume"],right["volume"],abs_tol=1e-8,rel_tol=1e-8)
result = {"schema": "house-beds-ifcopenshell-v1", "captures": [str(p.relative_to(root)) for p in captures], "beds_by_capture": rows}
(root / "house-bed-geometry.vectors.json").write_text(json.dumps(result, indent=2)+"\n")
print(json.dumps(result))
