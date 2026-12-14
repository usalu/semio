import json
from pathlib import Path

cases = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️reference-work/successor-address.json").read_text())
for case in cases:
    assert format(int(case["hash"], 16), "016x") == case["revision"]
    assert len(case["nodePath"]) == 3
print("Successor revision and paths agree with Python integer formatting")
