import json
import re
import sqlite3
from pathlib import Path


cases = json.loads(Path(__file__).with_suffix(".json").read_bytes())
editor = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
manifest = (editor / "🛂️manifest/🦀️.rs").read_text()

with sqlite3.connect(":memory:") as sql:
    for case in cases:
        action = case["action"]
        kinds = re.findall(r'\("' + re.escape(action) + r'",[^\n]*ActionKind::(\w+)', manifest)
        expected = sql.execute(
            "SELECT CASE WHEN ? THEN 'Mutation' ELSE 'View' END",
            (case["canPublishArtifact"],),
        ).fetchone()[0]
        assert kinds == [expected], (action, expected, kinds)

print(f"{len(cases)} gesture declarations agree with SQLite.")
