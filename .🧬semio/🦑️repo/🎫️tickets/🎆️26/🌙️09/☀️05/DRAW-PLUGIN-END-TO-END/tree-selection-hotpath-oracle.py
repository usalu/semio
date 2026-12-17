#!/usr/bin/env python3
"""🌳️ Independently check the neutral tree click vectors with SQLite JSON and relational order."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("tree-selection-hotpath-fixture.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE ranked(id TEXT, rank INTEGER)")
rows = db.execute("""
WITH RECURSIVE nodes(value, ordering) AS (
  SELECT item.value, printf('%08d/%08d',section.key,item.key)
  FROM json_each(?) section, json_each(section.value, '$.items') item
  UNION ALL
  SELECT child.value, nodes.ordering || '/' || printf('%08d',child.key)
  FROM nodes, json_each(nodes.value, '$.items') child
)
SELECT json_extract(value, '$.id') FROM nodes ORDER BY ordering
""", (json.dumps(fixture["sections"]),)).fetchall()
db.executemany("INSERT INTO ranked VALUES (?, ?)", [(row[0], index) for index, row in enumerate(rows)])
for case in fixture["cases"]:
    selected, target, anchor = case["selected"], case["target"], case.get("anchor")
    mods = case["mods"]
    if case["mode"] == "single":
        output, next_anchor = [target], target
    elif mods.get("shiftKey"):
        resolved = db.execute("SELECT id, rank FROM ranked WHERE id IN (?, ?)", (anchor, target)).fetchall()
        by_id = dict(resolved)
        if anchor in by_id and target in by_id:
            lo, hi = sorted((by_id[anchor], by_id[target]))
            output = [row[0] for row in db.execute("SELECT id FROM ranked WHERE rank BETWEEN ? AND ? ORDER BY rank", (lo, hi))]
            next_anchor = anchor
        else:
            output, next_anchor = [target], target
    elif mods.get("metaKey") or mods.get("ctrlKey"):
        output = [value for value in selected if value != target]
        if target not in selected: output.append(target)
        output, next_anchor = list(dict.fromkeys(output)), target
    else:
        output, next_anchor = [target], target
    assert output == case["expected"] and next_anchor == case["expectedAnchor"], (case["name"], output, next_anchor)
print(f"SQLite tree selection oracle: {len(fixture["cases"])} cases passed")
