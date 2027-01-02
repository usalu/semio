from pathlib import Path
from importlib.metadata import version
import ifcopenshell
import ifcopenshell.geom

assert version("ifcopenshell") == "0.8.4.post1"
root = Path(__file__).parent
guid = "00000000000000000000Fe"
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)

for filename, expected in [("🗑️generated/section-pagination/model.ifc", (-0.35, 0.35)), ("ifc-wall-body-centered.ifc", (-0.7, 0.0))]:
    model = ifcopenshell.open(str(root / filename))
    wall = model.by_guid(guid)
    assert wall.is_a("IfcWall")
    shape = ifcopenshell.geom.create_shape(settings, wall)
    vertices = shape.geometry.verts
    xs = vertices[0::3]
    actual = (min(xs), max(xs))
    assert all(abs(a - b) < 1e-8 for a, b in zip(actual, expected)), (filename, actual, expected)
    print(filename, "world x extents", actual)

for filename, offset in [("🗑️generated/section-pagination/model.ifc", 0.0), ("ifc-wall-body-centered.ifc", -0.35)]:
    model = ifcopenshell.open(str(root / filename))
    walls = model.by_type("IfcWall")
    assert len(walls) == 66
    for wall in walls:
        index = int(wall.Name.removeprefix("Section target ")) - 1
        assert 0 <= index < 66
        shape = ifcopenshell.geom.create_shape(settings, wall)
        vertices = shape.geometry.verts
        xs, ys, zs = vertices[0::3], vertices[1::3], vertices[2::3]
        center_x = round(index * 0.95, 2) + offset
        center_y = 0.03 if index % 2 else -0.02
        actual = (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))
        expected = (center_x - 0.35, center_x + 0.35, center_y - 0.15, center_y + 0.15, 0.0, 3.0)
        assert all(abs(a - b) < 1e-8 for a, b in zip(actual, expected)), (wall.Name, actual, expected)
    print(filename, "independently verified wall solids", len(walls))
