"""🧪 Drives actual source-binding code through simulated original context ports."""
import json
from pathlib import Path
import subprocess
import sys
import jsonschema
root = Path(__file__).parent
table = json.loads((root / "xlsx-actor-original-source-cases.json").read_text())
jsonschema.validate(table, json.loads((root / "xlsx-actor-original-source-cases.schema.json").read_text()))
for case in table["cases"]:
    actual = subprocess.run([sys.argv[1], case["id"]], check=True, text=True, capture_output=True).stdout.strip()
    assert actual == case["expect"], (case["id"], actual)
print("actual source-binding port passed", len(table["cases"]), "cases; context and actor owner simulated")
