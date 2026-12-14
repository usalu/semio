"""🚪️ Verify Office dispatch against an independent IFC reader."""
import hashlib
import json
from pathlib import Path
import sys
import ifcopenshell

ticket = Path(__file__).parent
vector = json.loads((ticket / "office-opening-host-vectors.json").read_text())
source = Path(sys.argv[1])
capture = (ticket / vector["capture"]).resolve()
assert hashlib.sha256(source.read_bytes()).hexdigest() == vector["source_sha256"]
assert hashlib.sha256(capture.read_bytes()).hexdigest() == vector["capture_sha256"]
snapshot = json.loads(source.read_text())
assert len(snapshot["openings"]) == vector["opening_count"]
assert sorted(snapshot["openings"])[vector["opening_ordinal"]] == vector["opening"]
assert sorted(snapshot["curtain_walls"])[vector["curtain_ordinal"]] == vector["host"]
opening = snapshot["openings"][vector["opening"]]
assert opening["host"] == vector["host"] and "Door" in opening["kind"]
assert vector["host"] not in snapshot["walls"]

model = ifcopenshell.open(str(capture))
wall = next(w for w in model.by_type("IfcCurtainWall") if w.Tag == vector["host"])
door = next(d for d in model.by_type("IfcDoor") if d.Tag == vector["filler"])
aggregate = next(r for r in wall.IsDecomposedBy if door in r.RelatedObjects)
assert aggregate.is_a("IfcRelAggregates")
assert door.OverallWidth == vector["width"] and door.OverallHeight == vector["height"]
assert not door.FillsVoids
assert all(o.Tag != vector["opening"] for o in model.by_type("IfcOpeningElement"))
assert len(model.by_type("IfcOpeningElement")) == vector["opening_count"] - 1
print(f'{vector["opening"]} routes to curtain ordinal {vector["curtain_ordinal"]} and its aggregate door')
