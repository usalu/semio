"""🧪 Check the original download completion fixture with SQLite."""
import json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🧪️tests/🧫️fixtures/🔣️.json").read_text())
row = sqlite3.connect(':memory:').execute("select json_extract(?, '$.download.ephemeralBackingSlots'), json_extract(?, '$.download.busyRetainsOwner'), json_extract(?, '$.download.canceledDownloads')", (json.dumps(fixture),) * 3).fetchone()
assert row == (1, 1, 0), row
print('original completion fixture', *row)
