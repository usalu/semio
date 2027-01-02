"""🔗️ Independent shared-versus-last Arc lease cases."""
import json, sqlite3
from pathlib import Path
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
fixture = next(root.rglob("🧫️fixtures/curve-source-close.json"))
cases = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    expected = db.execute("select 2 - ?", (case["lastLease"],)).fetchone()[0]
    assert expected == case["strongBeforeClose"], case
print(f"{len(cases)} independent Arc lease cases passed")
