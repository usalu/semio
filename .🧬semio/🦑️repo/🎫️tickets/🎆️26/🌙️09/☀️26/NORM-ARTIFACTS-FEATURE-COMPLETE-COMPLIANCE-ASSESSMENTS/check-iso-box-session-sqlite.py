"""🧪 Verify the neutral box-session dimensions with SQLite arithmetic."""
import json
import sqlite3
from pathlib import Path
ROOT = Path(__file__).resolve().parents[7]
FIXTURE = ROOT / "✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-session/🧪️tests/🔣️.json"
fixture = json.loads(FIXTURE.read_text())
row = sqlite3.connect(":memory:").execute("select json_extract(?, '$[0]'), json_extract(?, '$[1]'), json_extract(?, '$[2]'), json_extract(?, '$[0]') * json_extract(?, '$[1]') * json_extract(?, '$[2]')", [json.dumps(fixture["dimensions"])] * 6).fetchone()
assert row == (2, 4, 3, 24), row
assert fixture["cancelAt"] == ["birth", "session", "topology", "ready"]
print("XYZ and volume", *row)

publication = json.loads((ROOT / "✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🔣️.json").read_text())
values = json.dumps(publication["dimensions"])
assert sqlite3.connect(":memory:").execute("select json_extract(?, '$[0]') * json_extract(?, '$[1]') * json_extract(?, '$[2]')", [values] * 3).fetchone()[0] == 24
assert publication["handoffCancellation"] == "close-only"
assert publication["publishedHandoffCancellation"] == "close-only"
assert publication["writerCancelAfter"] == [0, 1, 32, 100000]
assert publication["expected"] == "certified"
assert publication["cancelAt"] == ["keys", "key-allocated", "staged", "published", "ready"]
print("publication fixture", publication["expected"], len(publication["cancelAt"]))
