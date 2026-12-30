import json
import sqlite3
from pathlib import Path

path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/native-packet-tests.json")
cases = json.loads(path.read_text())["cases"]
db = sqlite3.connect(":memory:")
for case in cases:
    p = case["packet"]
    ok = set(p) == {"sheet", "row", "column", "arrays", "cells"} and isinstance(p["sheet"], str) and 1 <= p["row"] <= 1048576 and 0 <= p["column"] <= 16383
    rows = p["cells"]
    ok &= 1 <= sum(map(len, rows)) <= 16384
    for row in rows:
        for value in row:
            ok &= value is None or isinstance(value, (bool, int, float, str)) or isinstance(value, dict) and len(value) == 1 and any(isinstance(value.get(key), str) for key in ("formula", "error"))
    db.execute("drop table if exists occupied")
    db.execute("create table occupied(row integer, col integer, unique(row,col))")
    for a in p["arrays"]:
        if set(a) != {"top", "left", "bottom", "right", "formula"} or not a["formula"].strip() or a["top"] > a["bottom"] or a["left"] > a["right"]:
            ok = False
            continue
        for row in range(a["top"], a["bottom"] + 1):
            if row >= len(rows) or a["right"] >= len(rows[row]):
                ok = False
                continue
            for col in range(a["left"], a["right"] + 1):
                try: db.execute("insert into occupied values (?,?)", (row, col))
                except sqlite3.IntegrityError: ok = False
    assert bool(ok) == case["valid"], case["name"]
print("native clipboard fixture JSON/SQLite oracle passed")
