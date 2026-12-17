import sqlite3
import sys
from pathlib import Path

fixture = Path(sys.argv[1])
db = sqlite3.connect(":memory:")
db.executescript("""
    CREATE TABLE expected (ring INTEGER PRIMARY KEY, width INTEGER);
    CREATE TABLE actual (ring INTEGER, identity TEXT);
    CREATE TABLE rings (ring INTEGER PRIMARY KEY);
""")
checked = 0
for line in fixture.read_text(encoding="utf-8").splitlines():
    name, widths, layout, expected = line.split("|")
    db.execute("DELETE FROM expected")
    db.execute("DELETE FROM actual")
    db.execute("DELETE FROM rings")
    ring_rows = layout.split(";") if layout else []
    db.executemany("INSERT INTO rings VALUES (?)", ((ring,) for ring in range(len(ring_rows))))
    db.executemany("INSERT INTO expected VALUES (?, ?)", enumerate(map(int, widths.split())))
    db.executemany(
        "INSERT INTO actual VALUES (?, ?)",
        ((ring, identity) for ring, row in enumerate(ring_rows) for identity in row.split()),
    )
    accepted, = db.execute("""
        WITH observed AS (
            SELECT rings.ring, COUNT(actual.identity) AS width
            FROM rings LEFT JOIN actual ON rings.ring = actual.ring GROUP BY rings.ring
        )
        SELECT EXISTS (SELECT 1 FROM observed)
           AND NOT EXISTS (SELECT * FROM observed EXCEPT SELECT * FROM expected)
           AND NOT EXISTS (SELECT * FROM expected EXCEPT SELECT * FROM observed)
           AND NOT EXISTS (SELECT ring FROM observed WHERE width < 3 AND (ring = 0 OR width > 0))
           AND NOT EXISTS (SELECT identity FROM actual GROUP BY identity HAVING COUNT(*) > 1)
           AND NOT EXISTS (
               SELECT identity FROM actual
               WHERE length(identity) != 18 OR substr(identity, 1, 2) != 'v-'
                  OR substr(identity, 3) GLOB '*[^0-9a-f]*'
           )
    """).fetchone()
    assert bool(accepted) == (expected == "accept"), name
    checked += 1
print(f"SQLite agreed on {checked} footprint identity ring cases")

db.execute("CREATE TABLE positions (ring INTEGER, slot INTEGER, width INTEGER, identity TEXT UNIQUE)")
layout, *edits = Path(sys.argv[2]).read_text(encoding="utf-8").splitlines()
for ring, text in enumerate(layout.split(";")):
    points = text.split()
    db.executemany(
        "INSERT INTO positions VALUES (?, ?, ?, ?)",
        ((ring, slot, len(points), identity) for slot, identity in enumerate(points)),
    )

for line in edits:
    name, operation, previous, identity, next_id, result = line.split("|")
    if operation == "remove":
        row = db.execute("""
            SELECT current.ring, current.slot
            FROM positions AS current
            JOIN positions AS before ON before.ring = current.ring
                AND current.slot = (before.slot + 1) % before.width
            JOIN positions AS after ON after.ring = current.ring
                AND after.slot = (current.slot + 1) % current.width
            WHERE before.identity = ? AND current.identity = ? AND after.identity = ?
              AND current.width > 3
        """, (previous, identity, next_id)).fetchone()
    else:
        restore_first = operation == "restore-first"
        row = db.execute("""
            SELECT before.ring, CASE WHEN ? THEN 0 ELSE before.slot + 1 END
            FROM positions AS before
            JOIN positions AS after ON after.ring = before.ring
                AND after.slot = (before.slot + 1) % before.width
            WHERE before.identity = ? AND after.identity = ?
              AND (NOT ? OR after.slot = 0)
              AND NOT EXISTS (SELECT 1 FROM positions WHERE identity = ?)
              AND length(?) = 18 AND substr(?, 1, 2) = 'v-'
              AND substr(?, 3) NOT GLOB '*[^0-9a-f]*'
        """, (restore_first, previous, next_id, restore_first, identity, identity, identity, identity)).fetchone()
    expected = None if result == "refuse" else tuple(map(int, result.split(",")))
    assert row == expected, name

print(f"SQLite agreed on {len(edits)} footprint identity edit cases")
