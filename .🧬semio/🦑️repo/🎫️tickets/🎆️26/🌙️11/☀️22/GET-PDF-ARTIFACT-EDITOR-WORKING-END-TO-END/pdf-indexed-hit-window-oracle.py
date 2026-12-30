import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE lines (page INTEGER, line INTEGER, text TEXT, PRIMARY KEY (page, line))")
    for case in fixture["indexedHitWindows"]:
        db.execute("DELETE FROM lines")
        db.executemany("INSERT INTO lines VALUES (?, ?, ?)", (
            (page, line, fixture["page"]["text"])
            for page in range(case["pages"])
            for line in range(fixture["page"]["lines"])
        ))
        start, end = case["shown"]
        rows = db.execute("""
            WITH hits AS (
                SELECT page, ROW_NUMBER() OVER (ORDER BY page, line) - 1 AS hit
                FROM lines WHERE page < ? AND instr(text, ?) > 0
            )
            SELECT page, hit FROM hits WHERE page >= ? AND page < ? ORDER BY hit
        """, (case["scan"], case["query"], start, end)).fetchall()
        assert [page for page, _ in rows] == [
            page for page in case["rows"] for _ in range(fixture["page"]["lines"])
        ], case
        active = next((index for index, (_, hit) in enumerate(rows) if hit == case["active"]), None)
        assert active == case["keptActive"], case

    for case in fixture["indexedHitRequests"]:
        matches = db.execute("SELECT instr(?, ?) > 0", (fixture["page"]["text"], case["query"])).fetchone()[0]
        per_page = fixture["page"]["lines"] if matches else 0
        pages, hits = db.execute("""
            WITH ordered(found) AS (SELECT ? * ?),
            selected(pages) AS (SELECT CASE WHEN ? < found THEN ? ELSE ? END FROM ordered)
            SELECT pages, pages * ? FROM selected
        """, (case["scan"], per_page, case["required"], case["scan"], case["pages"], per_page)).fetchone()
        assert (pages, hits) == (case["scanned"], case["hits"]), case
print(f'{len(fixture["indexedHitWindows"])} page-window and {len(fixture["indexedHitRequests"])} indexed hit cases matched SQLite')
