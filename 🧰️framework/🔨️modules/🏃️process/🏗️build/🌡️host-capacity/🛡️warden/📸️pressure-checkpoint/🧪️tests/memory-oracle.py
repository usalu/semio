import json
from pathlib import Path
import sqlite3

for case in json.loads(Path(__file__).with_name("memory.json").read_text()):
    if not case["rows"]:
        assert case["want"] is None
        continue
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE sample(pid, parent, birth, rss)")
    db.executemany("INSERT INTO sample VALUES (?, ?, ?, ?)", [(r["pid"], r["parent"], r.get("s"), r.get("r")) for r in case["rows"] if r["pid"] != 0])
    db.execute("CREATE TABLE managed(pid PRIMARY KEY, birth)")
    roots = {g["pid"]: g["birth"] for g in case["grants"]}
    for subject in case["subjects"]:
        roots.setdefault(subject, next(r["s"] for r in case["rows"] if r["pid"] == subject))
    db.executemany("INSERT INTO managed VALUES (?, ?)", roots.items())
    leaves = db.execute("""
        WITH RECURSIVE one AS (SELECT pid, parent, birth, rss, count(*) AS copies FROM sample GROUP BY pid),
        chain(origin, node, parent, birth, result, depth) AS (
          SELECT pid, pid, parent, birth, NULL, 0 FROM one
          UNION ALL
          SELECT origin, p.pid, p.parent, p.birth,
            CASE WHEN c.depth >= 32 OR current.copies <> 1 OR c.birth IS NULL THEN 'unknown'
              WHEN m.pid IS NOT NULL THEN CASE WHEN m.birth = c.birth THEN 'managed' ELSE 'unknown' END
              WHEN c.parent = 0 THEN 'unmanaged'
              WHEN p.copies = 1 AND p.birth < c.birth THEN NULL ELSE 'unknown' END, depth + 1
          FROM chain c JOIN one current ON current.pid=c.node LEFT JOIN managed m ON m.pid=c.node LEFT JOIN one p ON p.pid=c.parent
          WHERE c.result IS NULL
        )
        SELECT c.result, o.copies, o.rss FROM chain c JOIN one o ON o.pid=c.origin WHERE c.result IS NOT NULL
    """).fetchall()
    got = {category: [0, 0, 0, False] for category in ("managed", "unmanaged", "unknown")}
    for category, copies, rss in leaves:
        row = got[category]
        row[0] += 1
        if copies != 1 or rss is None:
            row[1] += 1
        else:
            row[2] += rss
    for row in got.values():
        if row[2] > 2**53 - 1:
            row[2:] = [None, True]
        elif row[0] and row[0] == row[1]:
            row[2] = None
    assert got == case["want"], (case["name"], got)
    print(case["name"])
