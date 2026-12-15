from pathlib import Path
import base64
import json
import sqlite3

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "✏️s").is_dir())
fixture = next((root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap").rglob("🧫️preview/🔣️.json"))
rows = json.loads(fixture.read_text())["cursorCases"]
case = next(row for row in rows if row["id"] == "mounted-keep-preview-64")
width, height, palette = case["width"], case["height"], case["paletteSequence"]
pixels = bytes(palette[index % len(palette)] for index in range(width * height))
assert base64.b64decode(base64.b64encode(pixels), validate=True) == pixels
actual = [(index % width, index // width, color) for index, color in enumerate(pixels)]
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE palette (position INTEGER PRIMARY KEY, color INTEGER NOT NULL)")
db.executemany("INSERT INTO palette VALUES (?, ?)", enumerate(palette))
expected = db.execute("WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i+1 < ?) SELECT i % ?, i / ?, color FROM n JOIN palette ON position = i % ? ORDER BY i", (width * height, width, width, len(palette))).fetchall()
assert actual == expected and len(actual) == 4096
geometry = db.execute("WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i+1 < ?) SELECT (i % ?) + 0.2, (i / ?) + 0.2 FROM n ORDER BY i", (width * height, width, width)).fetchall()
assert geometry == [(x + 0.2, y + 0.2) for x, y, _ in actual]
rectangles = db.execute("WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i+1 < ?) SELECT (i % ?) + 0.2, (i / ?) + 0.2, ((i % ?) + 0.2) + 0.6, ((i / ?) + 0.2) + 0.6 FROM n ORDER BY i", (width * height, width, width, width, width)).fetchall()
assert rectangles == [(x + 0.2, y + 0.2, (x + 0.2) + 0.6, (y + 0.2) + 0.6) for x, y, _ in actual]
print(f"{len(actual)} row-major pins match SQLite")
