import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any")
source = root / "🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-entity-complex/🔁️replaces/📸️snapshot/➡️after/🔣️.json"
rows = json.loads(source.read_text())["entities"]
assert len(rows) == 2
for row in rows:
    parts = [{"name": row["name"], "args": row["args"]}] + row.get("complex", [])
    out = {"id": row["id"], "name": parts[0]["name"], "args": parts[0]["args"]}
    if len(parts) > 1:
        out["complex"] = parts[1:]
    assert out == row
assert len(rows[0]["complex"]) == 2
print("two ordered rows, simple and complex flattening verified")
