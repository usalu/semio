"""📐 Verify a Layout STEP export with the registered independent Part 21 reader."""
import json
from pathlib import Path
import sys

from steputils import p21

fixture = json.loads(Path(__file__).with_name("layout-transfer-oracles.json").read_text(encoding="utf-8"))
expected = fixture["expected"]
step = p21.readfile(sys.argv[1])
schemas = step.header.entities["FILE_SCHEMA"].params[0]
assert any(schema.startswith("AUTOMOTIVE_DESIGN") for schema in schemas), "STEP AP214 schema"
polylines = []
annotations = []
for section in step.data:
    for instance in section.instances.values():
        entity = getattr(instance, "entity", None)
        if entity is None:
            continue
        if entity.name == "POLYLINE":
            polylines.append(entity.params)
        if entity.name == "TEXT_LITERAL_WITH_EXTENT":
            annotations.append(entity.params)
assert any(polyline[0] == expected["frame"] for polyline in polylines), "STEP authored frame"
assert any(annotation[1] == expected["story"] for annotation in annotations), "STEP authored annotation"
print(json.dumps({"polylines": len(polylines), "annotations": len(annotations)}))
