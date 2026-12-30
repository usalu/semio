"""📐 Inspect the unmodified IFC terrain with an independent geometry implementation."""
import hashlib
import json
import math
from pathlib import Path
import sys

sys.path.insert(0, sys.argv[1])
import ifcopenshell
import ifcopenshell.geom
from ifcopenshell.util.shape import get_volume

source = Path(sys.argv[2])
assert hashlib.sha256(source.read_bytes()).hexdigest() == "378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca"
model = ifcopenshell.open(str(source))
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
shape = ifcopenshell.geom.create_shape(settings, model.by_id(752))
points = [shape.geometry.verts[i:i+3] for i in range(0, len(shape.geometry.verts), 3)]
faces = [shape.geometry.faces[i:i+3] for i in range(0, len(shape.geometry.faces), 3)]
area = 0.0
zero = 0
for face in faces:
    a, b, c = [points[index] for index in face]
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - a[i] for i in range(3)]
    cross = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]]
    size = math.hypot(*cross)
    zero += size == 0
    area += size / 2
print(json.dumps({"ifcopenshell": ifcopenshell.version, "product": 752, "vertices": len(points), "triangles": len(faces), "zeroTriangles": zero, "areaM2": area, "orientedVolumeM3": get_volume(shape.geometry)}))
