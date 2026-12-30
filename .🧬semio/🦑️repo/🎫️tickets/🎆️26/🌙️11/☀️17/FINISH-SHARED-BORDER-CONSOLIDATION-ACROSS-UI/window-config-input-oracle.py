"""🧮️ Resolve portable Window config input cases through SQLite joins."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/"
    "♻️publication-retirement-authority/window-config-input.json"
).read_text())
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE roster (id TEXT PRIMARY KEY, kind TEXT NOT NULL, mounted BOOLEAN NOT NULL)")
    database.executemany("INSERT INTO roster VALUES (:id, :kind, :mounted)", fixture["instances"])
    for case in fixture["cases"]:
        input_id, fault = database.execute("""
            WITH request(id, kind) AS (VALUES (COALESCE(:target, :source), :kind))
            SELECT CASE WHEN roster.kind = request.kind AND roster.mounted THEN roster.id END,
                   CASE WHEN roster.id IS NULL THEN 'absent from its roster'
                        WHEN roster.kind <> request.kind THEN 'has the wrong kind'
                        WHEN NOT roster.mounted THEN 'has no mounted partition' END
            FROM request LEFT JOIN roster USING (id)
        """, {**case, "source": fixture["source"], "kind": fixture["kind"]}).fetchone()
        assert (input_id, fault) == (case.get("input"), case.get("fault")), case
print(f"{len(fixture['cases'])} exact Window config input cases passed using SQLite")
