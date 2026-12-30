"""🧪 Drives actual source-binding code through simulated original context ports."""
import json
from pathlib import Path
import subprocess
import sys
import jsonschema
root = Path(__file__).parent
table = json.loads((root / "xlsx-typed-actor-gate-cases.json").read_text())
jsonschema.validate(table, json.loads((root / "xlsx-typed-actor-gate-cases.schema.json").read_text()))
for case in table["cases"]:
    actual = subprocess.run([sys.argv[1], case["id"]], check=True, text=True, capture_output=True).stdout.strip()
    assert actual == case["expect"], (case["id"], actual)
print("typed actor gate port passed", len(table["cases"]), "cases; typed gate, context, funding and actor simulated")
