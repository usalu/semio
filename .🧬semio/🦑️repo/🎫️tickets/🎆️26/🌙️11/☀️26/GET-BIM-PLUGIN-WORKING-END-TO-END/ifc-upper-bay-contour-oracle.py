#!/usr/bin/env python3
"""🌙️ Compare source-pinned Upper and Ground Bay contour rows."""
from pathlib import Path
import hashlib, json
import ifcopenshell
v = json.loads((Path(__file__).parent / "ifc-upper-bay-contour-vectors.json").read_text())
p = Path(__file__).parent / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest() == v["sourceSha256"]
doc = ifcopenshell.open(str(p))
for a,b in v["circlePairs"]:
    x,y=doc.by_id(a),doc.by_id(b)
    assert x.is_a("IfcCircle") and y.is_a("IfcCircle")
    assert x.Position.id() == y.Position.id() == v["sharedAxis"] and x.Radius == y.Radius
for a,b in v["trimPairs"]:
    x,y=doc.by_id(a),doc.by_id(b)
    assert x.is_a("IfcTrimmedCurve") and y.is_a("IfcTrimmedCurve")
    assert x.SenseAgreement == y.SenseAgreement
    assert [v.id() for v in x.Trim1] == [v.id() for v in y.Trim1]
    assert [v.id() for v in x.Trim2] == [v.id() for v in y.Trim2]
for a,b in v["polylinePairs"]:
    x,y=doc.by_id(a),doc.by_id(b)
    assert [v.id() for v in x.Points] == [v.id() for v in y.Points]
assert doc.by_id(v["priorMaterial"]).is_a("IfcMaterialLayerSetUsage")
print("verified equal contour geometry and typed predecessor")
