"""📐 Independently measure the official parameterized-curve extrusions."""
import hashlib
import json
import math
from pathlib import Path
import sys

sys.path.insert(0, sys.argv[1])
import ifcopenshell
import ifcopenshell.geom
from ifcopenshell.util.shape import get_volume

for path in map(Path, sys.argv[2:]):
    model = ifcopenshell.open(str(path))
    settings = ifcopenshell.geom.settings()
    settings.set('use-world-coords', True)
    for product in [77, 131, 180]:
        shape = ifcopenshell.geom.create_shape(settings, model.by_id(product))
        points = list(zip(*[iter(shape.geometry.verts)] * 3))
        print(json.dumps({'file': path.name, 'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'ifcopenshell': ifcopenshell.version, 'product': product, 'vertices': len(points), 'triangles': len(shape.geometry.faces) // 3, 'bounds': [[min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]], 'volumeM3': get_volume(shape.geometry)}))
