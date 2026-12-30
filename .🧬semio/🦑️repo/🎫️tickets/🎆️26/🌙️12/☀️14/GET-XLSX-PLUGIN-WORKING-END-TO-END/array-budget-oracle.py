"""Check neutral aggregate array-planning budget cases independently."""
import json
from pathlib import Path
from jsonschema import validate

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard")
cases = json.loads((root / "🧪️tests/🧫️fixtures/array-budget.json").read_text())
schema = {"type":"array","items":{"type":"object","additionalProperties":False,"required":["id","worksheetWork","styleWork","areas","accepted"],"properties":{"id":{"type":"string"},"worksheetWork":{"type":"integer","minimum":0},"styleWork":{"type":"integer","minimum":0},"areas":{"type":"array","items":{"type":"integer","minimum":0}},"accepted":{"type":"boolean"}}}}
validate(cases, schema)
for case in cases:
    areas = case["areas"]
    total = sum((case["worksheetWork"] + sum(areas) * 64 + area * 10) * (area + 4) * 2 + case["styleWork"] * 4 for area in areas)
    assert (total <= 1048576) == case["accepted"], case["id"]
print(f"{len(cases)} aggregate array budget cases passed")
