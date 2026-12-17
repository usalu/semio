#!/usr/bin/env python3
"""🧪 Verifies the neutral artboard root case against SQLite JSON traversal."""
import json
import sqlite3
from pathlib import Path

ticket = Path(__file__).parent
case = json.loads((ticket / "artboard-root-cursor-cases.json").read_text())
fixture = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json")
with sqlite3.connect(":memory:") as db:
    actual = db.execute("""select json_extract(layer.value, '$.id'), json_extract(layer.value, '$.width'), json_extract(layer.value, '$.height')
        from json_each(?) fixture join json_each(fixture.value, '$.document.layers') layer
        where json_extract(fixture.value, '$.name')=? and layer.key=?""", (fixture.read_text(), case["fixture"], case["index"])).fetchall()
assert actual == [(case["id"], case["width"], case["height"])], actual
print("SQLite root oracle:", actual[0])
