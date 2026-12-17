"""🐍️ Replays implementation capture limits with the SQLite math engine."""
import json
import sqlite3
from pathlib import Path

here = Path(__file__).parent
policy = json.loads((here.parents[3] / "🔣️.json").read_text(encoding="utf-8"))["promotion"]["verify"]
cases = json.loads((here / "🔣️.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
for row in cases:
    limit, = db.execute(
        "select max(1, min(?, ? / ?, ? / ?))",
        (policy["stageParallel"], row["cores"], policy["stageCoreShare"],
         row["spareMegabytes"], policy["stageMegabytes"]),
    ).fetchone()
    assert limit == row["workers"], row["name"]
print(f"{len(cases)} implementation capture capacity vectors passed")
