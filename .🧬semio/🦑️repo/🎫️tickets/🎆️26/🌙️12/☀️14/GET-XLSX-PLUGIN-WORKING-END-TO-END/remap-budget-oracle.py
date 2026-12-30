"""Check neutral aggregate remap budget cases independently."""
import json
from pathlib import Path
import jsonschema

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard")
cases = json.loads((root / "🧪️tests/🧫️fixtures/remap-budget.json").read_text())
schema = {"type":"array","items":{"type":"object","additionalProperties":False,"required":["id","unique","worksheetWork","styleBytes","themeDiffers","accepted"],"properties":{"id":{"type":"string"},"unique":{"type":"integer","minimum":0},"worksheetWork":{"type":"integer","minimum":0},"styleBytes":{"type":"integer","minimum":0},"themeDiffers":{"type":"boolean"},"accepted":{"type":"boolean"}}}}
jsonschema.validate(cases, schema)
for case in cases:
    charge = case["unique"] * ((20 if case["themeDiffers"] else 6) * 262144 + 4 * case["worksheetWork"] + 8 * case["styleBytes"])
    assert (charge <= 8388608) == case["accepted"], case["id"]
print(f"{len(cases)} aggregate remap budget cases passed")
