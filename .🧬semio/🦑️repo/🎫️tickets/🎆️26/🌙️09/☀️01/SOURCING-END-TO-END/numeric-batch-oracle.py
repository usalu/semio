import json
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🔢️set-numeric-cells/🧪️tests/numeric-batch.json")
connection = sqlite3.connect(":memory:")
for case in json.loads(fixture.read_text())["cases"]:
    if case["accepted"]:
        actual = connection.execute("select cast(? as real)", (case["lexeme"],)).fetchone()[0]
        assert actual == case["value"], case["id"]
print("SQLite agrees with accepted numeric fixture values")
