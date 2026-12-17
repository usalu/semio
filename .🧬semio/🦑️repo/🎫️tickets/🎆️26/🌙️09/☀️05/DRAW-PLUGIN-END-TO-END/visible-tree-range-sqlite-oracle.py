#!/usr/bin/env python3
"""🌳️ Check visible range laws using SQLite recursive traversal and transactions."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("visible-tree-range-fixture.json").read_text())
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE row_data(path TEXT PRIMARY KEY, parent TEXT, ordinal INTEGER NOT NULL, target TEXT, default_open INTEGER NOT NULL);
CREATE TABLE disclosure(path TEXT PRIMARY KEY, is_open INTEGER NOT NULL);
CREATE TABLE selected(ordinal INTEGER PRIMARY KEY, target TEXT NOT NULL);
""")
for row in fixture["rows"]:
    db.execute("INSERT INTO row_data VALUES (?, ?, ?, ?, ?)", (row["path"], row["parent"], row["order"], row["target"], int(row.get("defaultOpen", False))))

visible_sql = """
WITH RECURSIVE visible(path, target, sort_key, is_open) AS (
  SELECT r.path, r.target, printf('%08d', r.ordinal), COALESCE(d.is_open, r.default_open)
  FROM row_data r LEFT JOIN disclosure d ON d.path=r.path WHERE r.parent IS NULL
  UNION ALL
  SELECT r.path, r.target, v.sort_key || '/' || printf('%08d',r.ordinal), COALESCE(d.is_open, r.default_open)
  FROM row_data r JOIN visible v ON r.parent=v.path LEFT JOIN disclosure d ON d.path=r.path WHERE v.is_open=1
)
SELECT path, target FROM visible WHERE target IS NOT NULL ORDER BY sort_key
"""
steps = 0
for case in fixture["cases"]:
    db.execute("DELETE FROM disclosure")
    db.executemany("INSERT INTO disclosure VALUES (?, ?)", [(path, int(opened)) for path, opened in case["open"].items()])
    db.execute("DELETE FROM selected")
    db.executemany("INSERT INTO selected VALUES (?, ?)", enumerate(case["initialSelected"]))
    anchor = case["anchor"]
    for step in case["steps"]:
        steps += 1
        before = [row[0] for row in db.execute("SELECT target FROM selected ORDER BY ordinal")]
        if step["revision"] != case["revision"]:
            assert step.get("expectedRefusal") == "stale-revision", case["name"]
            outcome = before
        else:
            visible = db.execute(visible_sql).fetchall()
            paths = [row[0] for row in visible]
            assert anchor in paths and step["target"] in paths, (case["name"], paths)
            lo, hi = sorted((paths.index(anchor), paths.index(step["target"])))
            outcome = [row[1] for row in visible[lo:hi + 1]]
            with db:
                db.execute("DELETE FROM selected")
                db.executemany("INSERT INTO selected VALUES (?, ?)", enumerate(outcome))
        actual = [row[0] for row in db.execute("SELECT target FROM selected ORDER BY ordinal")]
        assert actual == outcome == step["expectedSelected"], (case["name"], actual, step["expectedSelected"])
        assert anchor == step["expectedAnchor"], case["name"]
        if step.get("expectedRefusal"):
            assert actual == before, case["name"]
print(f"SQLite visible range oracle: {len(fixture["cases"])} cases, {steps} steps passed")
