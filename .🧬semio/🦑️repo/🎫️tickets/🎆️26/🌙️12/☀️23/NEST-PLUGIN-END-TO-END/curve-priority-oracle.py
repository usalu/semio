"""📏️ Check the straight-line priority fixture using SQLite ordering."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("curve-priority-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table item(copy integer primary key, length real)")
    db.executemany("insert into item values (?, ?)", [(e["copy"], e["length"]) for e in fixture["elements"]])
    for case in fixture["cases"]:
        order = {"input": "copy", "shortest": "length asc, copy", "longest": "length desc, copy"}[case["priority"]]
        rows = db.execute("select copy, length from item order by " + order).fetchall()
        cursor = 0
        placed, unplaced = [], []
        for copy, length in rows:
            if cursor + length <= fixture["curveLength"]:
                placed.append(copy)
                cursor += length + fixture["gap"]
            else:
                unplaced.append(copy)
        assert sorted(placed) == case["placed"] and sorted(unplaced) == case["unplaced"]
    pinned = fixture["pinned"]
    length, = db.execute("select length from item where copy = ?", (pinned["copy"],)).fetchone()
    left = pinned["distance"] - length / 2
    right = pinned["distance"] + length / 2
    db.execute("create table occupied(left_edge real, right_edge real)")
    db.execute("insert into occupied values (?, ?)", (left, right))
    placed, unplaced = [pinned["copy"]], []
    cursor = 0
    for copy, size in db.execute("select copy, length from item where copy != ? order by copy", (pinned["copy"],)).fetchall():
        start = cursor
        for a, b in db.execute("select left_edge, right_edge from occupied order by left_edge"):
            if start + size <= a:
                break
            if start < b:
                start = b
        if start + size <= fixture["curveLength"]:
            placed.append(copy)
            cursor = start + size
            db.execute("insert into occupied values (?, ?)", (start, cursor))
        else:
            unplaced.append(copy)
    assert sorted(placed) == pinned["placed"] and sorted(unplaced) == pinned["unplaced"]
print("Curve priority fixture passed SQLite reference")
