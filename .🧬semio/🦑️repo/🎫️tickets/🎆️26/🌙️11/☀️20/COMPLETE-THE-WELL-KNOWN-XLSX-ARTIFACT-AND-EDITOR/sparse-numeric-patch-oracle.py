"""🧪 Compare sparse numeric patch sites with SQLite and the standard XML parser."""

import json
import math
from pathlib import Path
import sqlite3
import xml.etree.ElementTree as ET


ticket = Path(__file__).parent
root = ticket.resolve().parents[6]
directory = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️numeric-batch/🎯️semantic"
law = json.loads((directory / "🧪️tests/sparse-text.json").read_text())
schema = json.loads((directory / "sparse-text.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table original(path text primary key, text text)")
db.execute("create table edits(ordinal integer primary key, path text, value text)")


def locations(node, path=()):
    if node.text is not None:
        yield json.dumps((*path, 0)), node.text
    for index, child in enumerate(node):
        yield from locations(child, (*path, index))


db.executemany("insert into original values (?, ?)", locations(ET.fromstring(law["worksheetXml"])))
def finite(text, limit):
    if text is None or not 1 <= len(text.encode()) <= limit:
        return False
    try:
        return math.isfinite(float(text))
    except ValueError:
        return False


limit = schema["properties"]["old"]["maxLength"]
depth = schema["properties"]["path"]["minItems"]
for case in law["edges"]:
    db.execute("delete from edits")
    paths = [tuple(path) for path in case["paths"]]
    if case.get("change") == "duplicate":
        paths[1] = paths[1][:1] + paths[0][1:2] + paths[1][2:]
    db.executemany("insert into edits values (?, ?, ?)", ((index, json.dumps(path), value) for index, (path, value) in enumerate(zip(paths, case["values"], strict=True))))
    admitted = case.get("change") not in {"metadata", "added", "empty"}
    leaves = []
    previous = None
    if admitted:
        for encoded, old, new in db.execute("select e.path, original.text, e.value from edits e left join original on e.path = original.path order by e.ordinal"):
            path = json.loads(encoded)
            if len(path) != depth or not finite(old, limit) or not finite(new, limit) or (previous is not None and previous >= path):
                admitted = False
                break
            leaves.append([path, old, new])
            previous = path
    assert (admitted, leaves) == (case["accepted"], case["leaves"]), case["id"]
print(f"{len(law['edges'])} sparse patch fixture cases passed in SQLite and the standard XML parser")
