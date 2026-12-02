from pathlib import Path
import hashlib
import json

import ifcopenshell
import ifcopenshell.geom


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"
fixture = json.loads((root / "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc4x3/🔣️.json").read_text())
assert hashlib.sha256(source.read_bytes()).hexdigest() == fixture["sourceSha256"]
model = ifcopenshell.open(str(source))
walls = model.by_type("IfcWall")
assert len(walls) == 1
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
shape = ifcopenshell.geom.create_shape(settings, walls[0])
positions = list(shape.geometry.verts)
bounds = [[fn(positions[axis::3]) for axis in range(3)] for fn in (min, max)]
for observed, expected in zip(bounds, fixture["bounds"], strict=True):
    for have, want in zip(observed, expected, strict=True):
        assert abs(have - want) <= fixture["tolerance"]
triangles = len(shape.geometry.faces) // 3
assert triangles == fixture["minimumTriangles"]
print(f"{model.schema_identifier}: one wall, {len(positions) // 3} vertices, {triangles} triangles, bounds {bounds}")
