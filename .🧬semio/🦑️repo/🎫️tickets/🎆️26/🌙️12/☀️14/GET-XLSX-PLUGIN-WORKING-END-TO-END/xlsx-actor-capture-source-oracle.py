"""🧪 Run neutral cases against actual ActorCapture with simulated effect ports."""
import json
from pathlib import Path
import subprocess
import sys
import jsonschema
root = Path(__file__).parent
table = json.loads((root / "xlsx-actor-capture-source-cases.json").read_text())
jsonschema.validate(table, json.loads((root / "xlsx-actor-capture-source-cases.schema.json").read_text()))
for case in table["cases"]:
    actual = subprocess.run([sys.argv[1], case["id"]], check=True, text=True, capture_output=True).stdout.strip()
    assert actual == case["expect"], (case["id"], actual)
print("actual ActorCapture port passed", len(table["cases"]), "cases; grants, shared value and retirement simulated")
