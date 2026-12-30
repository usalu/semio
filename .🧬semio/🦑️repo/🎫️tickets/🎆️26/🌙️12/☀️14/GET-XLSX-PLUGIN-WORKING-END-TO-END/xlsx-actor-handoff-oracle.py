"""🧪 Run neutral cases against the standalone logical actor-owner prototype."""
import json
from pathlib import Path
import subprocess
import sys
import jsonschema

root = Path(__file__).parent
table = json.loads((root / "xlsx-actor-handoff-cases.json").read_text())
jsonschema.validate(table, json.loads((root / "xlsx-actor-handoff-cases.schema.json").read_text()))
for case in table["cases"]:
    output = subprocess.run([sys.argv[1], case["id"]], check=True, text=True, capture_output=True).stdout.strip()
    assert output == case["outcome"], (case["id"], output)
print("actor ownership prototype passed", len(table["cases"]), "neutral cases; simulated source and grants only")
