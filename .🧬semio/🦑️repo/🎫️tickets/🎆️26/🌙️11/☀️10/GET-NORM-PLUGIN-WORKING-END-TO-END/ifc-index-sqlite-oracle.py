#!/usr/bin/env python3
"""🧮️ Independent SQLite witness for ordinal order and catalogue membership."""
import json, sqlite3
from pathlib import Path

cases = json.loads((Path(__file__).parent / "ifc-index-order-cases.json").read_text())
for case in cases:
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE class(i INTEGER, id TEXT); CREATE TABLE series(i INTEGER, id TEXT, class_id TEXT); CREATE TABLE product(i INTEGER, id TEXT, series_id TEXT);")
    db.executemany("INSERT INTO class VALUES (?,?)", enumerate(case["classes"]))
    db.executemany("INSERT INTO series VALUES (?,?,?)", ((i, row["id"], row["class"]) for i, row in enumerate(case["series"])))
    db.executemany("INSERT INTO product VALUES (?,?,?)", ((i, row["id"], row["series"]) for i, row in enumerate(case["products"])))
    for table, field in (("class", "classOrder"), ("series", "seriesOrder"), ("product", "productOrder")):
        ordered = [row[0] for row in db.execute(f"SELECT i FROM {table} ORDER BY id COLLATE BINARY, i")]
        assert ordered == case[field], (case["id"], field, ordered)
    duplicates = []
    for table in ("class", "series", "product"):
        duplicates += [f"{table}:{row[0]}" for row in db.execute(f"SELECT id FROM {table} GROUP BY id COLLATE BINARY HAVING COUNT(*) > 1 ORDER BY id COLLATE BINARY")]
    missing = [row[0] for row in db.execute("SELECT p.id FROM product p WHERE NOT EXISTS (SELECT 1 FROM series s JOIN class c ON c.id = s.class_id COLLATE BINARY WHERE s.id = p.series_id COLLATE BINARY) ORDER BY p.id COLLATE BINARY, p.i")]
    assert duplicates == case["duplicates"], (case["id"], duplicates)
    assert missing == case["missing"], (case["id"], missing)
    db.close()
print(f"{len(cases)} independent SQLite ordering and membership vectors passed")
