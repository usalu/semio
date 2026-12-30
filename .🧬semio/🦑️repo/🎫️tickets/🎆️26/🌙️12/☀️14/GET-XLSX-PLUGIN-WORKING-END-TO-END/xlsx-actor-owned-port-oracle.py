"""🧪 Run neutral cases against source-extracted owner and simulated framework APIs."""
import json
from pathlib import Path
import subprocess
import sys
import jsonschema
root = Path(__file__).parent
table = json.loads((root / "xlsx-actor-owned-port-cases.json").read_text())
jsonschema.validate(table, json.loads((root / "xlsx-actor-owned-port-cases.schema.json").read_text()))
for case in table["cases"]:
    actual = subprocess.run([sys.argv[1], case["id"]], check=True, text=True, capture_output=True).stdout.strip()
    assert actual == case["expect"], (case["id"], actual)
print("source-extracted actor owner port passed", len(table["cases"]), "cases; framework and retirement simulated")
