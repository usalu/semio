import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/commit-witness-admission.json"
db = sqlite3.connect(":memory:")
for row in json.loads(fixture.read_text()):
    code = db.execute("select case when ? then 'interactive-job.commit-witness-unavailable' else null end", (row["requested"],)).fetchone()[0]
    assert code == row["code"], row
print("SQLite witness admission oracle: 2 cases passed")
