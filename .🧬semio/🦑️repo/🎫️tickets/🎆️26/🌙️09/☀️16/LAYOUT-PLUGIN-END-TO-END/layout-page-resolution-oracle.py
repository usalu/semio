"""🗂 Verify original paint order, inherited overrides and preview culling with SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️document/page-resolution.fixture.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE layers (parent INTEGER, ordinal INTEGER, name TEXT);
CREATE TABLE frames (parent INTEGER, ordinal INTEGER, id TEXT, layer TEXT, x INTEGER, visible INTEGER);
CREATE TABLE overrides (ordinal INTEGER, id TEXT, x INTEGER, visible INTEGER, locked INTEGER);
""")
for parent, layers, key in [(1, "parentLayers", "parent"), (0, "localLayers", "local")]:
    db.executemany("INSERT INTO layers VALUES (?, ?, ?)", [(parent, index, name) for index, name in enumerate(fixture[layers])])
    db.executemany("INSERT INTO frames VALUES (?, ?, ?, ?, ?, ?)", [(parent, index, *row) for index, row in enumerate(fixture[key])])
db.executemany("INSERT INTO overrides VALUES (?, ?, ?, ?, ?)", [(index, *row) for index, row in enumerate(fixture["overrides"])])
rows = db.execute("""
WITH projected AS (
    SELECT f.id, f.ordinal, f.parent, f.parent AND o.ordinal IS NULL AS inherited,
      CASE WHEN NOT f.parent AND f.id = 'dragged' THEN :drag ELSE COALESCE(o.x, f.x) END AS x,
      COALESCE(o.visible, f.visible) AS visible, COALESCE(o.locked, 0) AS locked,
      COALESCE(l.ordinal, 2147483647) AS layer_order
    FROM frames f
    LEFT JOIN layers l ON l.name = f.layer AND l.parent = f.parent
    LEFT JOIN overrides o ON f.parent AND o.id = f.id
      AND o.ordinal = (SELECT MIN(ordinal) FROM overrides WHERE id = f.id)
)
SELECT id, ordinal, parent, inherited, x, visible, locked FROM projected
WHERE x < :maximum ORDER BY parent DESC, layer_order, ordinal
""", {"drag": fixture["dragX"], "maximum": fixture["maximumX"]}).fetchall()
assert [list(row) for row in rows] == fixture["expected"], rows
print(f"{len(rows)} projected frame rows matched")
