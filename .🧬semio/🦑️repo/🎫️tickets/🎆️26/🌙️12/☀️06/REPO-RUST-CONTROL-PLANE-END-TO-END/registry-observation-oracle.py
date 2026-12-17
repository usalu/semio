"""🗂️ Check registry observations with SQLite's JSON parser and structural rows."""

import json
from pathlib import Path
import sqlite3

tools = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools")
authored = (tools / "🔣️.json").read_text()
cases = json.loads((tools / "🧪️tests/📖️registry/observation.json").read_text())
database = sqlite3.connect(":memory:")
def structure(document):
    return set(database.execute("select fullkey,type,atom from json_tree(?)", (document,)))
original = structure(authored)
for row in cases:
    mode = row["input"]
    if mode == "operational":
        modified = json.loads(authored)
        modified["tools"][0]["commands"][0] = "uncompiled-command"
        source = json.dumps(modified)
    elif mode == "formatting":
        source = json.dumps(json.loads(authored))
    elif mode == "literal":
        source = row["text"]
    else:
        source = authored
    (valid,) = database.execute("select json_valid(?)", (source,)).fetchone()
    if not valid:
        outcome = "unavailable"
    elif structure(source) == original:
        outcome = "trusted"
    else:
        (shape,) = database.execute("select json_type(?)", (source,)).fetchone()
        outcome = "changed" if shape == "object" else "unavailable"
    assert outcome == row["expected"], row
print(len(cases), "SQLite registry observations passed")
