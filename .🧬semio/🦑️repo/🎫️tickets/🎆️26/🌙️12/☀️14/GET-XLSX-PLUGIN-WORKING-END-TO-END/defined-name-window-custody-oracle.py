"""Validate the neutral window-custody cases, not the production handler."""
import json
from pathlib import Path
import jsonschema

root = Path(__file__).parent
cases = json.loads((root / "defined-name-window-custody.json").read_text())
schema = json.loads((root / "defined-name-window-custody.schema.json").read_text())
jsonschema.Draft202012Validator.check_schema(schema)
jsonschema.validate(cases, schema)
for case in cases["cases"]:
    expected = (case["capturedWindow"] == case["liveWindow"] and case["capturedConfig"] == case["liveConfig"] and case["displayedSheet"] == case["requestedSheet"])
    assert case["accepted"] == expected, case["name"]
print(f"validated {len(cases['cases'])} neutral custody cases")
