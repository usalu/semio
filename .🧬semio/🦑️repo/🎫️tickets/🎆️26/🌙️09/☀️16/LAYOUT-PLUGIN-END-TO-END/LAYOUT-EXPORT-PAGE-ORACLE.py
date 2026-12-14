import json
import sqlite3
import sys
with open(sys.argv[1], encoding="utf-8") as file:
    rows = json.load(file)
with sqlite3.connect(":memory:") as db:
    for row in rows:
        page = bytes(row["page"])
        initial = bytes(row["initial"])
        sql = """
        WITH state AS (
          SELECT :offset >= length(:page) OR :capacity < :declared
            OR length(:page) - :offset > :declared - length(:initial) AS refused
        ), copy AS (
          SELECT refused, CASE WHEN refused THEN 0
            ELSE min(length(:page) - :offset, :funded, 4096) END AS n
          FROM state
        )
        SELECT hex(:initial) || hex(substr(:page, :offset + 1, n)), :offset + n, refused FROM copy
        """
        got = db.execute(sql, {"offset":row["offset"],"page":page,"capacity":row["capacity"],"declared":row["declared"],"initial":initial,"funded":row["fundedBytes"]}).fetchone()
        assert got == (bytes(row["expected"]).hex().upper(),row["expectedOffset"],row["refused"]), row["name"]
print(f"{len(rows)} exact retained page vectors")
