"""📐 Verify official rounded T-section solids with IfcOpenShell and analytic area."""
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
assert hashlib.sha256(source.read_bytes()).hexdigest() == "94ca2a46961854a97905af421b1a5432c2c9d58229dadb07add1e4f354145046"
rounded = ifcopenshell.open(str(source))
square = ifcopenshell.open(str(source))
profile = rounded.by_id(220)
square.by_id(220).FilletRadius = 0.0
width, height = profile.FlangeWidth, profile.Depth
web, flange, radius = profile.WebThickness, profile.FlangeThickness, profile.FilletRadius
area = width * flange + web * (height - flange)
expected = 1 + (2 * (1 - math.pi / 4) * radius**2) / area
settings = ifcopenshell.geom.settings()
settings.set("mesher-linear-deflection", 0.000002)
settings.set("mesher-angular-deflection", 0.03)
rows = []
for number in range(2000, 2801, 100):
    arc = ifcopenshell.geom.create_shape(settings, rounded.by_id(number))
    sharp = ifcopenshell.geom.create_shape(settings, square.by_id(number))
    arc_volume, sharp_volume = abs(get_volume(arc.geometry)), abs(get_volume(sharp.geometry))
    assert arc_volume > sharp_volume > 0
    assert math.isclose(arc_volume / sharp_volume, expected, rel_tol=5e-5), (number, arc_volume, sharp_volume, expected)
    rows.append({"id": number, "roundedM3": arc_volume, "squareM3": sharp_volume, "triangles": len(arc.geometry.faces) // 3})
print(json.dumps({"ifcopenshell": ifcopenshell.version, "expectedVolumeRatio": expected, "beams": rows}))
