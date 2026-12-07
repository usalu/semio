"""📐 Verify Blueprint background projection independently with SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🖼️render-work/🧪️tests/blueprint-background.fixture.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE authored (ordinal INTEGER, x INTEGER, y INTEGER, width INTEGER, height INTEGER)")
db.executemany("INSERT INTO authored VALUES (?, ?, ?, ?, ?)", [(i, *row) for i, row in enumerate(fixture["guides"])])
rows = db.execute("""
WITH RECURSIVE columns(i) AS (
    SELECT 0 WHERE :count > 0 UNION ALL SELECT i + 1 FROM columns WHERE i + 1 < :count
), measures AS (
    SELECT (:width - :left - :right - (:count - 1) * :gutter) * 1.0 / :count AS column_width
), shapes AS (
    SELECT 0 AS band, 0 AS ordinal, 'layout.page-bg' AS id, 0 AS x, 0 AS y, :width AS width
    UNION ALL SELECT 1, 0, 'layout.guide.margin', :left, :top, :width - :left - :right
    UNION ALL SELECT 2, ordinal, 'layout.guide.guide', x, y, width FROM authored
    UNION ALL SELECT 3, i, 'layout.guide.column', :left + i * (column_width + :gutter), :top, column_width
        FROM columns CROSS JOIN measures
)
SELECT id, x, y, x + width FROM shapes ORDER BY band, ordinal
""", {"width": fixture["page"][0], **fixture["margins"], **fixture["columns"]}).fetchall()
assert [[name, [x, y], [right, y]] for name, x, y, right in rows] == fixture["expected"]
print(f"{len(rows)} Blueprint background rows matched")
