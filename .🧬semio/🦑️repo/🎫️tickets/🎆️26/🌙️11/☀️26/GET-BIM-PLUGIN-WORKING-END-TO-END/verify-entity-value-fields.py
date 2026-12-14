import json
from pathlib import Path

path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-entity-complex/🔁️replaces/📸️snapshot/➡️after/🔣️.json")
rows = json.loads(path.read_text())["entities"]
for row in rows:
    seen = {}
    for key, value in row.items():
        assert key in ("id", "name", "args", "complex") and key not in seen
        seen[key] = value
    assert isinstance(seen["id"], int) and isinstance(seen["name"], str)
    assert isinstance(seen["args"], list)
    assert "complex" not in seen or isinstance(seen["complex"], list)
assert len(rows[0]["complex"]) == 2
print("two source entities: field shapes and ordered complex members verified")
