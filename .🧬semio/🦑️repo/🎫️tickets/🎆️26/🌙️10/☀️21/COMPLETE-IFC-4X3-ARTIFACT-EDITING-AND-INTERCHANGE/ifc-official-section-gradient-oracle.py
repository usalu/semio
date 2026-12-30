"""📐 Compare analytic IFC alignment station frames with the installed independent geometry engine."""
import hashlib
import json
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket / "🗑️generated" / "ifcopenshell-oracle"))
import ifcopenshell
import ifcopenshell.geom
from ifcopenshell.api.alignment.util import evaluate_representation, evaluate_segment

path = Path(sys.argv[1])
model = ifcopenshell.open(str(path))
report = {"version": ifcopenshell.version, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
for identifier in (54, 79):
    curve = model.by_id(identifier)
    report[str(identifier)] = [
        {"station": station, "frame": evaluate_representation(curve, station).tolist()}
        for station in (0., 300., 400., 450., 550., 600., 900.)
    ]
for identifier in (55, 63, 71, 80, 88, 96):
    segment = model.by_id(identifier)
    report[str(identifier)] = [
        {"distance": dist, "frame": evaluate_segment(segment, dist).tolist()}
        for dist in (0., abs(segment.SegmentLength.wrappedValue) / 2)
    ]
settings = ifcopenshell.geom.settings()
settings.set("use-world-coords", True)
try:
    shape = ifcopenshell.geom.create_shape(settings, model.by_id(107))
    report["body"] = {"vertices": len(shape.geometry.verts) // 3, "triangles": len(shape.geometry.faces) // 3}
except RuntimeError as error:
    report["body_error"] = str(error)
print(json.dumps(report, separators=(",", ":"), allow_nan=False))
