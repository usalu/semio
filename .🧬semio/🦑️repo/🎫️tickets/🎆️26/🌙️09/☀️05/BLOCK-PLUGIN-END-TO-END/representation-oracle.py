import json
import sqlite3
from pathlib import Path

root = Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((root / "👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🧪️tests/🔬️unit/catalog-meshes.json").read_text())
rows = {row["id"]: row for row in fixture["catalog"]["parts"]}
resolved = []
for part in fixture["parts"]:
    world = part.get("3d", {})
    own = world.get("meshUrl")
    representations = rows.get(part.get("partKind"), {}).get("representations", [])
    if own and own.strip():
        url = own
    elif "representationId" in world:
        url = next((r["url"] for r in representations if r["id"] == world["representationId"]), None)
        url = url if url and url.strip() else None
    else:
        url = next((r["url"] for r in representations if r["url"].strip()), None)
    resolved.append(url)
assert resolved == fixture["resolved"]
assert len(set(filter(None, resolved))) + int(None in resolved) == 4
connection = sqlite3.connect(":memory:")
connection.executescript((root / "🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql").read_text())
columns = connection.execute("PRAGMA table_info(puzzle5_part_world)").fetchall()
assert len(columns) == 26
values = [1 if c[1] in ("id", "part_id") else "secondary" if c[1] == "representation_id" else ("finite" if c[1].endswith("numeric_class") else 0) if c[3] else None for c in columns]
connection.execute("INSERT INTO puzzle5_part_world VALUES (" + ",".join("?" for _ in values) + ")", values)
assert connection.execute("SELECT representation_id FROM puzzle5_part_world").fetchone()[0] == "secondary"
print("fixture and SQLite schema oracle passed", resolved)
