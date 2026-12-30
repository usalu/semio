"""🧪 Compare UTF-8 reporting projections with Python strings and SQLite counts."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("pdf-selection-preview-cases.json").read_text())
limit = fixture["limitBytes"]
connection = sqlite3.connect(":memory:")
for row in fixture["cases"]:
    parts = [text * count for text, count in row["parts"] if text and count]
    expected = "\n".join(parts)
    measured = connection.execute("SELECT length(group_concat(value, char(10))) FROM json_each(?)", [json.dumps(parts)]).fetchone()[0] or 0
    assert measured == row["characters"] == len(expected), row
    if not expected:
        continue
    for template in ("Selected text ({} characters): ", "Ausgewählter Text ({} Zeichen): "):
        header = template.format(measured)
        entire = (header + expected).encode()
        prefix = expected.encode()[:limit].decode(errors="ignore")
        streamed = (header + prefix).encode()
        def clipped(value):
            if len(value) <= limit:
                return value.decode()
            return value[:limit - len("…".encode())].decode(errors="ignore") + "…"
        assert clipped(entire) == clipped(streamed), row
        assert clipped(entire).endswith("…") == row["clipped"], row
print(f'{len(fixture["cases"])} selection text previews matched')
