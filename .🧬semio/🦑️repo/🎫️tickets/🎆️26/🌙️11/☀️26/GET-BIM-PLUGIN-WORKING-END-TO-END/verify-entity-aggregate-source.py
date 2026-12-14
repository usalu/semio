import json
from pathlib import Path

path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-entity-complex/🔁️replaces/📸️snapshot/➡️after/🔣️.json")
rows = json.loads(path.read_text())["entities"]
aggregate = rows[0]["complex"][1]["args"][1]
assert aggregate["kind"] == "aggregate"
assert [child["kind"] for child in aggregate["value"]] == ["unset", "derived", "integer", "enum"]
assert aggregate["value"][2]["value"] == -7
print("source aggregate order and child values verified")
